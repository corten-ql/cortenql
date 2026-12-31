//! What resolvers execute themselves: the selections of `ctx.query` and `ctx.mutation`, and the root fields that
//! references lead to.
use std::sync::Arc;

use apollo_compiler::ast::{self, OperationType as RootType, Selection, VariableDefinition};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::values_resolver::coerce_variable_values;

use crate::api::checker_result::{CheckerResult, CheckerResultContext};
use crate::api::engine::OperationType;
use crate::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::errors::SubqueryExecutionError;
use crate::api::execution_attribution::AttributionType;
use crate::api::options::ResolveSelectionSetOptions;
use crate::api::JsonMap;
use crate::hashing::sha256_hash;
use crate::runtime::execution::context::StandardExecutionContext;
use crate::runtime::execution::demand::{Asker, Demand, Origin, Part};
use crate::runtime::execution::object::{FieldValue, Object, Resolved};
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::read::{Reader, ToRead};
use crate::runtime::execution::reference::RootFieldReference;
use crate::runtime::execution::{internal_error, reference, told};
use crate::runtime::select::typename_syntax;
use crate::runtime::value::Outcome;

/// Executes selections on a root type for the resolver that has the context, and reads the result.
///
/// Fails with a `SubqueryExecutionError` if the selections are not on the root type, or if they do not fit the schema.
/// Failures of fields only show when the field is read.
pub async fn resolve_selections(
    context: &StandardExecutionContext,
    selection_set: &Arc<dyn EngineSelectionSet>,
    options: ResolveSelectionSetOptions,
) -> Outcome<Arc<dyn SyncEngineObjectData>> {
    let place = context.require_place()?;
    let (root_type, context_method) = match options.operation_type {
        OperationType::Query => (RootType::Query, "query"),
        OperationType::Mutation => (RootType::Mutation, "mutation"),
    };
    let object_type = place.operation.root_type(root_type)?;
    if object_type.name != selection_set.type_name() {
        return Err(subquery_failure(format!(
            "Cannot execute selections with type {} on schema root type {}",
            selection_set.type_name(),
            object_type.name
        )));
    }
    if root_type == RootType::Query && place.is_serial {
        // The resolver of a mutation can read, change something and read again.
        context.request.forget_loaded();
    }
    if root_type == RootType::Mutation {
        place.operation.scope.wait_for_cancelled_parts().await;
    }

    let is_resolver = options.attribution.attribution_type() == Some(AttributionType::Resolver);
    let resolver = context.current_resolver.clone().filter(|_| is_resolver);
    let build = || {
        let origin = Origin {
            asker: Asker::Resolver,
            fragments: Arc::default(),
            variables: Some(Arc::new(selection_set.variables()?)),
            attribution: options.attribution,
            caller: place.caller.clone().or(resolver),
            defers: false,
        };
        let demand = Demand::new(vec![Part::root(selection_set.to_executable_selection_set()?, Arc::new(origin))]);
        demand.plan(&context.request, &object_type)?;
        Ok(demand)
    };
    let demand = build().map_err(SubqueryExecutionError::query_plan_build_failed)?;

    let error_message = format!(
        "add it to the selection set provided to Context.{context_method}() in order to access it from the result"
    );
    let resolve = |part| async {
        let operation = place.operation.within(part, context.call.get().copied(), None)?;
        let root = match root_type {
            RootType::Query => operation.query()?,
            _ => operation.new_root(root_type, None)?,
        };
        operation.expect(&demand, root.object_type())?;
        add_on_new_stack(&root, demand).await?;
        let reader = Reader { error_message: &error_message, skip_access_check: false };
        reader.read(&root, &ToRead::new(selection_set.clone())).await
    };
    place.operation.scope.run_part(resolve).await
}

/// Operations can be within each other, and all of them together may need more than one stack.
async fn add_on_new_stack(object: &Object, demand: Arc<Demand>) -> Outcome<()> {
    let to = object.clone();
    object.operation().scope.start_on_new_stack(async move { to.add(&demand) }).wait().await
}

/// Resolves the field that a reference leads to, but nothing below it. `operation` is only for references to this path,
/// see [`Operation::of_references`]. The resolver of the field is told `selections`.
///
/// Fails if the path does not lead to a field, if an argument does not fit its type, and if the field fails.
pub async fn resolve_root_field(
    operation: &Arc<Operation>,
    reference: &RootFieldReference,
    selections: &Arc<dyn EngineSelectionSet>,
) -> Outcome<FieldValue> {
    let Some((field_name, namespaces)) = reference.root_field_path.split_last() else {
        return Err(InvalidArgumentError("rootFieldPath must not be empty".into()).into());
    };
    let field = root_field(operation, namespaces, field_name)?;
    let arguments = coerce_arguments(operation, &field, &reference.arguments)?;
    let mut object = operation.query()?;
    for namespace in namespaces {
        let value = resolve_field(&object, namespace, JsonMap::new(), None).await?;
        let Resolved::Object(found) = &value.resolved else {
            let message = format!("Root field reference namespace `{namespace}` did not resolve to an object");
            return Err(subquery_failure(message));
        };
        reference::loaded(found, &value).await?;
        object = found.clone();
    }
    resolve_field(&object, field_name, arguments, Some(selections)).await
}

/// Resolves one field of an object, but nothing below it, and waits for it and for its access check. The arguments must
/// be coerced.
async fn resolve_field(
    object: &Object,
    name: &str,
    arguments: JsonMap,
    selections: Option<&Arc<dyn EngineSelectionSet>>,
) -> Outcome<FieldValue> {
    let request = &object.operation().request;
    let mut syntax = Vec::new();
    for argument in arguments.keys() {
        let name = graphql_name(argument)?;
        let value = Node::new(ast::Value::Variable(name.clone()));
        syntax.push(Node::new(ast::Argument { name, value }));
    }
    let field = |alias| ast::Field {
        alias,
        name: Name::new_unchecked(name),
        arguments: syntax.clone(),
        directives: Default::default(),
        selection_set: Vec::new(),
    };
    let origin = Arc::new(Origin {
        asker: Asker::Reference,
        fragments: Arc::default(),
        variables: Some(Arc::new(arguments)),
        attribution: Default::default(),
        caller: None,
        defers: false,
    });
    let demand = |field| Demand::new(vec![Part::root(vec![Selection::Field(Node::new(field))], origin.clone())]);
    let mut wanted = demand(field(None));
    let mut plan = wanted.plan(request, object.object_type())?;
    if let Some(selections) = selections {
        if plan.fields.first().map(|field| told::is_selective(request, field)).transpose()?.unwrap_or(false) {
            // The value is only good for these selections.
            let printed = selections.print_as_field_set()?;
            wanted = demand(field(Some(graphql_name(&format!("_rfr_{}", sha256_hash(printed)))?)));
            plan = wanted.plan(request, object.object_type())?;
        }
    }
    let planned = plan.fields.first().ok_or_else(|| internal_error("Expected a field"))?;
    if let Some(selections) = selections {
        let _ = planned.told_all.set(Ok(Some(selections.clone())));
        let _ = planned.told_only_selected.set(Ok(Some(selections.clone())));
    }
    object.operation().expect(&wanted, object.object_type())?;
    add_on_new_stack(object, wanted.clone()).await?;
    let cell = object.cell(&planned.key)?;
    let value = cell.value().await.clone()?;
    match cell.check().await? {
        Some(CheckerResult::Error(error)) if error.is_error_for_resolver(&CheckerResultContext::default()) => {
            Err(error.error())
        }
        _ => Ok(value),
    }
}

/// Asks for an object without any of its fields, so that it is loaded and checked.
pub fn only_typename() -> Arc<Demand> {
    let origin = Origin {
        asker: Asker::Resolver,
        fragments: Arc::default(),
        variables: Some(Arc::default()),
        attribution: Default::default(),
        caller: None,
        defers: false,
    };
    Demand::new(vec![Part::root(vec![Selection::Field(typename_syntax())], Arc::new(origin))])
}

/// Finds the field that a path leads to. `namespaces` lead there from the query type.
fn root_field(operation: &Operation, namespaces: &[String], field_name: &str) -> Outcome<Node<ast::FieldDefinition>> {
    let schema = operation.request.full_schema.schema();
    let mut owner = operation.root_type(RootType::Query)?;
    for namespace in namespaces {
        let field = owner.fields.get(namespace.as_str()).ok_or_else(|| no_root_field(&owner, namespace))?;
        // A list has no single object to go on from.
        let object = schema.get_object(field.ty.inner_named_type()).filter(|_| !field.ty.is_list());
        owner = object.cloned().ok_or_else(|| {
            subquery_failure(format!("Root field reference namespace `{namespace}` is not an object"))
        })?;
    }
    owner.fields.get(field_name).map(|field| field.node.clone()).ok_or_else(|| no_root_field(&owner, field_name))
}
/// The error for a reference to a root field that the schema does not have.
fn no_root_field(owner: &GraphQLObjectType, field_name: &str) -> Error {
    subquery_failure(format!("The root field reference leads to `{field_name}`, which {} does not have", owner.name))
}

/// The arguments of a field as if they came from a client: input fields that were left out get their default values.
fn coerce_arguments(operation: &Operation, field: &ast::FieldDefinition, arguments: &JsonMap) -> Outcome<JsonMap> {
    let schema = operation.request.full_schema.schema();
    if let Some(unknown) = arguments.keys().find(|name| !field.arguments.iter().any(|it| it.name == name.as_str())) {
        let message = format!("The field `{}` does not have the argument `{unknown}`", field.name);
        return Err(InvalidArgumentError(message).into());
    }
    let has_value = |name: &str| arguments.get(name).is_some_and(|value| !value.is_null());
    let given = field.arguments.iter().filter(|argument| has_value(&argument.name));
    let definitions = given.map(|argument| VariableDefinition {
        name: argument.name.clone(),
        ty: argument.ty.clone(),
        default_value: None,
        directives: Default::default(),
    });
    let definitions: Vec<_> = definitions.collect();
    let mut coerced = arguments.clone();
    coerced.extend(coerce_variable_values(schema, &definitions, arguments)?);
    Ok(coerced)
}

/// A name in GraphQL syntax. Fails if the text is not one.
fn graphql_name(text: &str) -> Outcome<Name> {
    Name::new(text).map_err(|error| InvalidArgumentError(error.to_string()).into())
}

/// A `SubqueryExecutionError` without a cause.
fn subquery_failure(message: impl Into<String>) -> Error {
    SubqueryExecutionError::new(message, None).into()
}
