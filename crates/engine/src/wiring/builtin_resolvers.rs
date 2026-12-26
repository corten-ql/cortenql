//! Resolvers that every service gets: `Query.node`, `Query.nodes` and the fields that lead to a
//! `@namespaceType`. Upstream these go through module configuration files, in `service/runtime`.
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::Name;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::default_schema_factory::DefaultDirective;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::api::resolver_metadata::{ResolverMetadata, ResolverType};
use crate::api::JsonMap;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_helpers::is_node_type;
use crate::runtime::execution::field_resolver::FailedItem;
use crate::runtime::module_loading::module_resolvers::{FieldExecutors, ModuleResolvers};

/// The built-in resolvers for the fields that the schema has. Modules can not have resolvers for the
/// same fields.
pub fn builtin_modules(schema: &EngineSchema) -> Result<Vec<ModuleResolvers>, Throwable> {
    let (mut query_node, mut namespace_type) = (FieldExecutors::new(), FieldExecutors::new());
    let add = |resolvers: &mut FieldExecutors, parent: &Name, field: &str, name: &str, resolver_type, kind| {
        let resolver = BuiltinResolver {
            id: format!("{parent}.{field}"),
            metadata: ResolverMetadata::new(name, resolver_type, None),
            kind,
        };
        resolvers.push(((parent.to_string(), field.to_owned()), Arc::new(resolver)));
    };
    if let Some(query) = root_type(schema, OperationType::Query) {
        if query.fields.contains_key("node") {
            add(&mut query_node, &query.name, "node", "query-node-resolver", ResolverType::Node, Kind::Node);
        }
        if query.fields.contains_key("nodes") {
            add(&mut query_node, &query.name, "nodes", "query-nodes-resolver", ResolverType::Field, Kind::Nodes);
        }
    }
    for (parent, field, namespace) in namespace_fields(schema)? {
        let kind = Kind::Namespace(namespace);
        add(&mut namespace_type, &parent, &field, "namespace-type-resolver", ResolverType::Field, kind);
    }
    let modules = [("query_node", query_node), ("namespace_type", namespace_type)];
    let modules = modules.into_iter().filter(|(_, resolvers)| !resolvers.is_empty()).map(|(name, resolvers)| {
        ModuleResolvers::of_executors(format!("cortenql.builtin.{name}"), resolvers, Vec::new())
    });
    Ok(modules.collect())
}

/// The query or mutation type of the schema, if it has one.
fn root_type(schema: &EngineSchema, operation_type: OperationType) -> Option<&GraphQLObjectType> {
    schema.schema().get_object(schema.schema().root_operation(operation_type)?)
}

/// The fields that lead from the query and mutation types to namespaces, with the types of these.
fn namespace_fields(schema: &EngineSchema) -> Result<Vec<(Name, Name, GraphQLObjectType)>, Throwable> {
    let directive = DefaultDirective::NamespaceType.directive_name();
    let roots = [OperationType::Mutation, OperationType::Query];
    let mut pending: Vec<_> = roots.into_iter().filter_map(|root| root_type(schema, root)).collect();
    let mut visited = HashSet::new();
    let mut found = Vec::new();
    while let Some(parent) = pending.pop() {
        for (name, field) in &parent.fields {
            let namespace = schema.schema().get_object(field.ty.inner_named_type());
            let Some(namespace) = namespace.filter(|object| object.directives.has(directive)) else { continue };
            if !matches!(field.ty, Type::Named(_)) {
                let message = format!("Field '{}.{name}' has wrapped namespace type {}", parent.name, namespace.name);
                return Err(IllegalStateException(message).into());
            }
            found.push((parent.name.clone(), name.clone(), namespace.clone()));
            if visited.insert(&namespace.name) {
                pending.push(namespace);
            }
        }
    }
    Ok(found)
}

/// What a built-in resolver does.
enum Kind {
    /// `Query.node`: a reference to the node whose global ID is the `id` argument.
    Node,
    /// `Query.nodes`: a reference for each global ID in the `ids` argument, in the same order. An ID that is wrong
    /// is an error at its place.
    Nodes,
    /// Namespaces have no data of their own.
    Namespace(GraphQLObjectType),
}
/// The executor of a built-in field. It does not batch and requires no selections.
struct BuiltinResolver {
    /// The coordinate of the field, as `Type.field`.
    id: String,
    /// Names the resolver in metrics. Built-in resolvers have no module.
    metadata: ResolverMetadata,
    kind: Kind,
}
impl BuiltinResolver {
    /// The value of the field for these arguments.
    fn resolve(
        &self,
        arguments: &JsonMap,
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<EngineValue, Throwable> {
        match &self.kind {
            Kind::Node => node_reference(arguments.get("id"), context),
            Kind::Nodes => {
                let Some(JsonValue::Array(ids)) = arguments.get("ids") else {
                    let message = "Expected 'ids' argument to be a list. This should never occur.";
                    return Err(IllegalArgumentException(message.into()).into());
                };
                // A client can have an old ID, which must not cost it the other nodes.
                let node = |id| node_reference(Some(id), context).unwrap_or_else(FailedItem::value);
                Ok(ids.iter().map(node).collect::<Vec<_>>().into())
            }
            Kind::Namespace(object_type) => {
                let data = ResolvedEngineObjectData::new(object_type.clone(), Default::default());
                Ok(EngineValue::Object(Arc::new(data)))
            }
        }
    }
}

/// A reference to the node with this global ID. Nothing is loaded yet.
///
/// Fails if the ID is not a string, cannot be decoded, or names a type that is not an object type
/// that implements `Node`. If the client asks for the node, a type that it does not see is like one that does not
/// exist: its resolver does not run, and the error does not tell that there is such a type.
fn node_reference(id: Option<&JsonValue>, context: &Arc<dyn EngineExecutionContext>) -> Result<EngineValue, Throwable> {
    let failure = |message: String| Throwable::from(IllegalArgumentException(message));
    let Some(JsonValue::String(id)) = id else {
        let id = id.map_or("null".to_owned(), JsonValue::to_string);
        return Err(failure(format!("Expected GlobalID \"{id}\" to be a string. This should never occur.")));
    };
    let codec = context.global_id_codec();
    let decoded = codec.deserialize(id)?;
    let type_name = decoded.type_name;
    let found = format!("Expected GlobalId \"{id}\" with type name '{type_name}' to match a named object type");
    let not_found = || failure(format!("{found} in the schema"));
    let object_type = context.full_schema().schema().get_object(&type_name).ok_or_else(not_found)?;
    let execution = EngineExecutionContextImpl::of(context)?.execution.as_ref();
    let is_from_client = execution.is_some_and(|execution| execution.plan.is_from_client);
    let visible_schema = if is_from_client { context.scoped_schema() } else { &**context.full_schema() };
    visible_schema.schema().get_object(&type_name).ok_or_else(not_found)?;
    if !is_node_type(visible_schema, &type_name) {
        return Err(failure(format!("{found} that extends the Node interface")));
    }
    // An ID can be spelled in several ways. The node is loaded once for all of them, and clients that remember objects
    // by ID see only one.
    let id = codec.serialize(&type_name, &decoded.local_id);
    Ok(EngineValue::NodeReference(context.create_node_reference(&id, object_type)))
}

impl FieldResolverExecutor for BuiltinResolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn resolver_id(&self) -> &str {
        &self.id
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        let results = selectors.iter().map(|selector| (selector.clone(), self.resolve(&selector.arguments, context)));
        ready(Ok(results.collect())).boxed()
    }
}
