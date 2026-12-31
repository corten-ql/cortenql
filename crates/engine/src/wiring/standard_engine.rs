//! The engine: it takes an operation through parsing, validation and execution, and executes
//! selections for resolvers.
//!
//! The work itself is in `runtime`. This module prepares the state of a request and the parameters of
//! each execution, and implements the `Engine` trait of `api` on top of that.
use std::sync::Arc;

use apollo_compiler::ast::{self, Document, OperationDefinition, OperationType as RootType, VariableDefinition};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::values_resolver::coerce_variable_values;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine::{Engine, OperationType};
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::errors::SubqueryExecutionError;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::GraphQLError;
use crate::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::{ExecutionInput, JsonMap};
use crate::hashing::sha256_hash;
use crate::runtime::execution::context::{RequestState, RuntimeEngine};
use crate::runtime::execution::field_helpers::{collect_fields, is_selective};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::{
    fetch_object, is_mutation_or_subscription_field, resolve_shallow_field_result, ExecutionMode,
};
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters, PlanParameters};
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::execution::{checked_variables, execute, find_operation, OperationRequest, SentOperation};
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::tagged_metric::TaggedMetricInstrumentation;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::object_data::lazy::as_object_data;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::builder::{Parameters, RequiredPlans};
use crate::runtime::query_plan::cache::QueryPlanCache;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::error_handler::FieldErrorHandler;
use crate::runtime::select::{create_selections, create_selections_from_text};
use crate::runtime::value::Value;
use crate::wiring::document_cache::DocumentCache;
use crate::wiring::document_validation::{check_introspections, parse_and_validate};
use crate::wiring::engine_configuration::EngineConfiguration;
use crate::wiring::schema_registry::{SchemaNotFoundError, SchemaRegistry};

/// The result of an engine operation.
type Outcome<T> = Result<T, Error>;

/// The engine of a service. It has one for all schemas that clients can see. Cheap to clone.
#[derive(Clone)]
pub struct StandardEngine {
    shared: Arc<Shared>,
}

/// What the clones of an engine share.
struct Shared {
    /// The settings and hooks.
    config: EngineConfiguration,
    /// The resolvers and checkers of all modules.
    dispatcher_registry: Arc<DispatcherRegistry>,
    /// The valid documents that clients have sent.
    documents: DocumentCache,
    /// The schemas that clients see. Operations are validated against them.
    schemas: Arc<SchemaRegistry>,
    /// The schema that operations are executed against.
    full_schema: FullSchema,
    /// Builds query plans, and may cache them.
    query_plan_cache: Arc<QueryPlanCache>,
    /// The plans for what resolvers and access checks require. Each is built once.
    required_plans: Arc<RequiredPlans>,
    /// Turns the failure of a field into the errors of the response.
    error_handler: Arc<FieldErrorHandler>,
    /// The configured instrumentation, and in it the one for metrics if there is a meter registry.
    instrumentation: Arc<dyn Instrumentation>,
}

/// The operation of a request, ready to be executed: everything that the client sent is checked.
pub(super) struct Operation {
    /// The schema that the client sees. The document is valid for this one, and maybe not for others.
    schema: EngineSchema,
    /// The schema that the operation is executed against.
    active_schema: EngineSchema,
    document: Arc<Document>,
    /// The operation of the document that the client asked for.
    definition: Node<OperationDefinition>,
    /// The variables, with the default values of input fields filled in.
    variables: Arc<JsonMap>,
}

/// The operation of a valid document that the client asked for.
struct CheckedOperation {
    document: Arc<Document>,
    definition: Node<OperationDefinition>,
    /// Whether it asks about the schema.
    is_introspective: bool,
}

impl StandardEngine {
    /// Requests are executed against the full schema of `schemas`. It has everything, also what modules hide from
    /// others.
    ///
    /// If the configuration has a meter registry, the instrumentation for metrics runs within the configured one, so it
    /// does not measure that.
    pub fn new(
        schemas: Arc<SchemaRegistry>,
        config: EngineConfiguration,
        dispatcher_registry: Arc<DispatcherRegistry>,
    ) -> Self {
        let plan_cache = QueryPlanCache::new(config.metrics_recorder.clone(), config.query_plan_cache_bytes);
        let metrics = config.metrics_recorder.clone().map(|metrics_recorder| {
            let metrics: Arc<dyn Instrumentation> = Arc::new(TaggedMetricInstrumentation::new(metrics_recorder));
            metrics
        });
        let instrumentations = [config.instrumentation.clone()].into_iter().chain(metrics);
        let instrumentation = ChainedInstrumentation::of(instrumentations.collect());
        Self {
            shared: Arc::new(Shared {
                documents: DocumentCache::new(config.document_cache_bytes),
                error_handler: Arc::new(FieldErrorHandler {
                    error_reporter: config.resolver_error_reporter.clone(),
                    error_builder: config.resolver_error_builder.clone(),
                }),
                instrumentation,
                config,
                dispatcher_registry,
                full_schema: schemas.full_schema.clone(),
                schemas,
                query_plan_cache: Arc::new(plan_cache),
                required_plans: Arc::default(),
            }),
        }
    }

    /// Executes a request within the instrumentation.
    async fn execute_input(&self, input: ExecutionInput, is_incremental: bool) -> Outcome<EngineExecutionResult> {
        let instrumentation = self.instrumentation_for(&input)?;
        let execute = |input: ExecutionInput| {
            let instrumentation = &instrumentation;
            async move { self.execute_operation(&input, instrumentation, is_incremental).await }.boxed()
        };
        instrumentation.around_request(input, Box::new(execute)).await
    }

    /// The instrumentation for one execution of `input`.
    pub(super) fn instrumentation_for(&self, input: &ExecutionInput) -> Outcome<Arc<dyn Instrumentation>> {
        let shared = &self.shared.instrumentation;
        Ok(shared.for_request(input)?.unwrap_or_else(|| shared.clone()))
    }

    /// Executes the operation of a request. An operation that is not valid gives a result without `data`, and so does an
    /// unknown schema. So does a subscription, unless `is_incremental` says that the caller can take several results.
    async fn execute_operation(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        is_incremental: bool,
    ) -> Outcome<EngineExecutionResult> {
        let operation = match self.check_request(input, is_incremental)? {
            Ok(operation) => operation,
            Err(errors) => return Ok(refused(errors)),
        };
        if operation.definition.operation_type == RootType::Subscription {
            return self.start_subscription(input, instrumentation, operation).await;
        }
        self.execute_document(input, instrumentation, &operation, is_incremental, None).await
    }

    /// Checks everything that the client sent: the schema, the document, the name of the operation, whether it may be a
    /// subscription, and the variables. After this, a request only fails while it is executed.
    ///
    /// The inner `Err` has the mistakes of the client. The outer one is a mistake in the engine.
    fn check_request(
        &self,
        input: &ExecutionInput,
        is_incremental: bool,
    ) -> Outcome<Result<Operation, Vec<GraphQLError>>> {
        let schema = match self.shared.schemas.schema(&input.schema_id) {
            Ok(schema) => schema,
            Err(error) if error.is::<SchemaNotFoundError>() => {
                let message = format!("Schema not found for schemaId={}", input.schema_id);
                return Ok(Err(vec![GraphQLError::new(message)]));
            }
            Err(error) => return Err(error),
        };
        let CheckedOperation { document, definition, is_introspective } = match self.check_document(&schema, input) {
            Ok(operation) => operation,
            Err(errors) => return Ok(Err(errors)),
        };
        if definition.operation_type == RootType::Subscription && !is_incremental {
            let message = "This is a subscription, and only one result can be returned here";
            return Ok(Err(vec![GraphQLError::new(message)]));
        }
        // Questions about the schema get the answers that this client may see.
        let active_schema = if is_introspective { schema.clone() } else { (*self.shared.full_schema).clone() };
        let variables = checked_variables(&SentOperation {
            query: &input.operation_text,
            document: &document,
            definition: &definition,
            variables: &input.variables,
            scoped_schema: &schema,
            active_schema: &active_schema,
            max_argument_bytes: self.shared.config.query_limits.max_argument_bytes,
        })?;
        let variables = match variables {
            Ok(variables) => Arc::new(variables),
            Err(error) => return Ok(Err(vec![error])),
        };
        Ok(Ok(Operation { schema, active_schema, document, definition, variables }))
    }

    /// The document of a request, from the cache if it is there, and its operation that the client asked for. The
    /// `Err` has all syntax errors and validation errors, and the one for introspection that is not allowed.
    fn check_document(
        &self,
        schema: &EngineSchema,
        input: &ExecutionInput,
    ) -> Result<CheckedOperation, Vec<GraphQLError>> {
        let shared = &self.shared;
        let text = &input.operation_text;
        let prepare = || parse_and_validate(schema, &shared.config.query_limits, text);
        let prepared = shared.documents.get_or_prepare(schema, text, prepare);
        let mut errors = prepared.errors.to_vec();
        let Some(document) = prepared.document else { return Err(errors) };
        let definition = match find_operation(&document, input.operation_name.as_deref()) {
            Ok(definition) => definition.clone(),
            // The mistakes in the document come first.
            Err(error) if errors.is_empty() => return Err(vec![error]),
            Err(_) => return Err(errors),
        };
        let (is_introspective, introspection_error) = check_introspections(&document, &definition);
        errors.extend(introspection_error);
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(CheckedOperation { document, definition, is_introspective })
    }

    /// Executes an operation that is checked. `subscription` says what to do if it is a subscription.
    pub(super) async fn execute_document(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: &Operation,
        is_incremental: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Outcome<EngineExecutionResult> {
        let shared = &self.shared;
        execute(OperationRequest {
            request: self.request_state(input, instrumentation, operation, is_incremental, subscription),
            query: input.operation_text.as_str().into(),
            document: operation.document.clone(),
            definition: operation.definition.clone(),
            variables: operation.variables.clone(),
            root: EngineValue::Null,
            plan_cache: shared.query_plan_cache.clone(),
            error_handler: shared.error_handler.clone(),
        })
        .await
    }

    /// The state that all parts of one request share.
    fn request_state(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: &Operation,
        incremental_execution_enabled: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Arc<RequestState> {
        let Shared { config, dispatcher_registry, full_schema, .. } = &*self.shared;
        Arc::new(RequestState {
            full_schema: full_schema.clone(),
            scoped_schema: operation.schema.clone(),
            active_schema: operation.active_schema.clone(),
            request_context: input.request_context.clone(),
            dispatcher_registry: dispatcher_registry.clone(),
            instrumentation: instrumentation.clone(),
            missing_field_reporter: config.resolver_error_reporter.clone(),
            missing_field_errors_enabled: config.missing_field_errors_enabled,
            error_details_enabled: config.error_details_enabled,
            incremental_execution_enabled,
            subscription,
            required_plans: self.shared.required_plans.clone(),
            engine: Arc::new(self.clone()),
            max_argument_bytes: config.query_limits.max_argument_bytes,
            timeout: config.request_timeout,
            global_id_codec: config.global_id_codec.clone(),
            caches: Default::default(),
            #[cfg(test)]
            probe: config.probe.clone(),
        })
    }

    /// The query or mutation type of the full schema. Fails with a `SubqueryExecutionError` if the
    /// schema has none.
    fn root_type(&self, operation_type: OperationType) -> Outcome<&GraphQLObjectType> {
        let (root, name) = match operation_type {
            OperationType::Query => (RootType::Query, "query"),
            OperationType::Mutation => (RootType::Mutation, "mutation"),
        };
        let schema = self.shared.full_schema.schema();
        let object_type = schema.root_operation(root).and_then(|root| schema.get_object(root));
        object_type.ok_or_else(|| subquery_failure(format!("Schema does not have a {name} type")))
    }

    /// Executes selections on a root type for a resolver and reads the result.
    ///
    /// With `target`, the fields are resolved into that result, where others may wait for the same
    /// fields. Without it they get a new result. The fields of a mutation run one after the other, and
    /// what they require of the query type goes into a query result of their own.
    ///
    /// Fails with a `SubqueryExecutionError` if the selections are not on the root type, or if the
    /// plan or a field fails.
    async fn resolve_selections(
        &self,
        parameters: &Arc<ExecutionParameters>,
        selection_set: &Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
        target: Option<&ObjectEngineResult>,
    ) -> Outcome<Arc<dyn SyncEngineObjectData>> {
        let operation_type = options.operation_type;
        let root_type = self.root_type(operation_type)?;
        check_type_of_selections(selection_set, root_type)?;
        let parameters = &parameters.for_operation()?;

        // With a target, others may wait for the same fields.
        let is_shared = target.is_some();
        // The resolver of a mutation can read, change something and read again.
        if !is_shared && operation_type == OperationType::Query && is_in_mutation(parameters) {
            parameters.request.forget_loaded();
        }
        let root_result = target.cloned().unwrap_or_else(|| new_result(parameters, root_type));
        // What the fields of a mutation require of the query type is not shared with the request,
        // nor with other mutations.
        let query_result = match operation_type {
            OperationType::Query => root_result.clone(),
            OperationType::Mutation => new_result(parameters, self.root_type(OperationType::Query)?),
        };
        let (mode, context_method) = match operation_type {
            OperationType::Query => (ExecutionMode::Normal, "query"),
            OperationType::Mutation => (ExecutionMode::Serial, "mutation"),
        };
        let target = ChildQueryPlanTarget::IsolatedRootResults { root_result: root_result.clone(), query_result };
        let child = self.parameters_for(parameters, selection_set, options.attribution, target)?;

        if !is_shared && operation_type == OperationType::Mutation {
            child.constants.scope.wait_for_cancelled_parts().await;
        }
        let fetched = if is_shared {
            start_fetching(child, mode).wait().await
        } else {
            let scope = child.constants.scope.clone();
            scope.run_part(|part| start_fetching(child.in_scope(part), mode).wait()).await
        };
        fetched.map_err(SubqueryExecutionError::field_resolution_failed)?;

        let error_message = format!(
            "add it to the selection set provided to Context.{context_method}() in order to access it from the result"
        );
        let reader = Reader { error_message: &error_message, skip_access_check: false };
        Ok(Arc::new(reader.read(&root_result, Some(selection_set)).await?))
    }

    /// The parameters to execute selections for a resolver.
    fn parameters_for(
        &self,
        parent: &Arc<ExecutionParameters>,
        selection_set: &Arc<dyn EngineSelectionSet>,
        attribution: ExecutionAttribution,
        target: ChildQueryPlanTarget,
    ) -> Outcome<Arc<ExecutionParameters>> {
        let build = || {
            let plan = self.shared.query_plan_cache.build_from_selections(
                &self.plan_parameters(),
                &**selection_set,
                Some(attribution),
                &FragmentDefinitions::default(),
            )?;
            parent.for_child_plan(&plan, Arc::new(selection_set.variables()?), target)
        };
        build().map_err(|failure| SubqueryExecutionError::query_plan_build_failed(failure).into())
    }

    /// The parameters for planning the selections of resolvers, against the full schema.
    fn plan_parameters(&self) -> Parameters {
        let Shared { full_schema, dispatcher_registry, .. } = &*self.shared;
        Parameters {
            query: "".into(),
            schema: (**full_schema).clone(),
            client_schema: (**full_schema).clone(),
            registry: dispatcher_registry.clone(),
            dispatcher_registry: dispatcher_registry.clone(),
        }
    }

    /// Resolves a root field reference: first the namespaces on the path, then the field itself, with
    /// the arguments passed as variables. The field and its arguments are checked before anything is resolved.
    /// Returns what the resolver of the field returned, or `None` for null. The selections are printed into the field
    /// for the resolver to look at.
    ///
    /// Fails if the path does not lead to a field, if an argument does not fit its type, and if the resolver returned
    /// something that is not an object.
    async fn resolve_reference(
        &self,
        parent: &Arc<ExecutionParameters>,
        path: &[String],
        arguments: &JsonMap,
        selection_set: &Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
        let Some((field_name, namespaces)) = path.split_last() else {
            return Err(InvalidArgumentError("rootFieldPath must not be empty".into()).into());
        };
        let (owner_type, field) = self.root_field(namespaces, field_name)?;
        let arguments = self.coerce_arguments(field, arguments)?;
        let selected_field = self.select_field(&parent.request, owner_type, field_name, &arguments, selection_set)?;

        let parent = parent.for_operation()?;
        let parent = parent.with_plan(PlanParameters {
            caller_override: options.caller.or_else(|| parent.plan.caller_override.clone()),
            query_engine_result: parent.request.query_result_of_references(&parent.plan.query_engine_result, path),
            ..PlanParameters::clone(&parent.plan)
        });

        let owner = self.resolve_namespaces(&parent, namespaces, &options.attribution).await?;
        let target = ChildQueryPlanTarget::ExplicitObjectResult(owner);
        let object_parameters = self.parameters_for(&parent, &selected_field, options.attribution, target)?;
        let collected = collect_fields(owner_type, &object_parameters)?;
        let fields: Vec<_> = collected.fields.values().cloned().collect();
        let [field] = fields.as_slice() else {
            let message = format!("Expected a single field for the root field reference `{field_name}`");
            return Err(InvalidArgumentError(message).into());
        };
        let field_parameters = object_parameters.for_field(owner_type, field)?;
        // The value can be another reference, so this needs a new stack as well.
        let (scope, field) = (field_parameters.constants.scope.clone(), field.clone());
        let resolved = async move { resolve_shallow_field_result(&field_parameters, &field).await };
        let result = scope.start_on_new_stack(resolved).wait().await?;
        object_of_reference(&result)
    }

    /// Finds a field of the schema with the object type that has it. `namespaces` lead there from the query type.
    fn root_field(
        &self,
        namespaces: &[String],
        field_name: &str,
    ) -> Outcome<(&GraphQLObjectType, &ast::FieldDefinition)> {
        let schema = self.shared.full_schema.schema();
        let mut owner = self.root_type(OperationType::Query)?;
        for namespace in namespaces {
            let field = owner.fields.get(namespace.as_str()).ok_or_else(|| no_root_field(owner, namespace))?;
            // A list has no single object to go on from.
            let object = schema.get_object(field.ty.inner_named_type()).filter(|_| !field.ty.is_list());
            owner = object.ok_or_else(|| {
                subquery_failure(format!("Root field reference namespace `{namespace}` is not an object"))
            })?;
        }
        let field = owner.fields.get(field_name).ok_or_else(|| no_root_field(owner, field_name))?;
        Ok((owner, field))
    }

    /// Selects a field of `owner_type`, with its arguments as variables and `selection_set` below it.
    fn select_field(
        &self,
        request: &RequestState,
        owner_type: &GraphQLObjectType,
        field_name: &str,
        arguments: &JsonMap,
        selection_set: &Arc<dyn EngineSelectionSet>,
    ) -> Outcome<Arc<dyn EngineSelectionSet>> {
        let mut variables = selection_set.variables()?;
        let arguments = arguments_as_variables(arguments, &mut variables)?;
        // The resolver may look at the selections, but they are not resolved here. They have values of the client, so
        // they must not be printed and parsed again.
        let selections = selection_set.to_executable_selection_set()?;
        // A selective resolver is told what the place selects, so other selections must not get the same result.
        let field_type = owner_type.fields[field_name].ty.inner_named_type();
        let alias = match is_selective(request, &owner_type.name, field_name, field_type)? {
            true => {
                let print = |selection: &ast::Selection| selection.serialize().no_indent().to_string();
                let printed: Vec<_> = selections.iter().map(print).collect();
                Some(graphql_name(&format!("_rfr_{}", sha256_hash(printed.join(" "))))?)
            }
            false => None,
        };
        let field = ast::Field {
            alias,
            name: graphql_name(field_name)?,
            arguments,
            directives: Default::default(),
            selection_set: selections,
        };
        let field = ParsedSelections {
            selections: vec![ast::Selection::Field(Node::new(field))],
            ..ParsedSelections::empty(owner_type.name.as_str())
        };
        create_selections(&self.shared.full_schema, field, variables)
    }

    /// The arguments of a field as if they came from a client: input fields that were left out get their default values.
    ///
    /// An argument that does not exist, or a null, is refused where the field is executed.
    fn coerce_arguments(&self, field: &ast::FieldDefinition, arguments: &JsonMap) -> Outcome<JsonMap> {
        let schema = self.shared.full_schema.schema();
        let mut definitions = Vec::new();
        for argument in &field.arguments {
            let has_value = arguments.get(argument.name.as_str()).is_some_and(|value| !value.is_null());
            if has_value {
                definitions.push(VariableDefinition {
                    name: argument.name.clone(),
                    ty: argument.ty.clone(),
                    default_value: None,
                    directives: Default::default(),
                });
            }
        }
        let mut coerced = arguments.clone();
        coerced.extend(coerce_variable_values(schema, &definitions, arguments)?);
        Ok(coerced)
    }

    /// Resolves fields that only group other fields, and gives the object at the end of the path.
    async fn resolve_namespaces(
        &self,
        parameters: &Arc<ExecutionParameters>,
        path: &[String],
        attribution: &ExecutionAttribution,
    ) -> Outcome<ObjectEngineResult> {
        let mut current = parameters.plan.query_engine_result.clone();
        if path.is_empty() {
            return Ok(current);
        }
        // From the inside to the outside: `a { b { __typename } }`.
        let mut selections = "__typename".to_owned();
        for name in path.iter().rev() {
            selections = format!("{name} {{ {selections} }}");
        }
        let query_type = &self.root_type(OperationType::Query)?.name;
        let selections =
            create_selections_from_text(&self.shared.full_schema, query_type, &selections, JsonMap::new())?;
        let options = ResolveSelectionSetOptions { attribution: attribution.clone(), ..Default::default() };
        self.resolve_selections(parameters, &selections, options, Some(&current)).await?;
        for name in path {
            let key = Key::new(graphql_name(name)?, None, JsonMap::new());
            let result = current.fetch_for_resolver(&key, None).await?;
            let EngineResult::Object(namespace) = &result.engine_result else {
                let message = format!("Root field reference namespace `{name}` did not resolve to an object");
                return Err(subquery_failure(message));
            };
            current = namespace.clone();
        }
        Ok(current)
    }
}

/// The result of a request that was not executed.
fn refused(errors: Vec<GraphQLError>) -> EngineExecutionResult {
    EngineExecutionResult::Complete(ExecutionResult::from_errors(errors))
}

/// The error for a reference to a root field that the schema does not have.
fn no_root_field(owner: &GraphQLObjectType, field_name: &str) -> Error {
    subquery_failure(format!("The root field reference leads to `{field_name}`, which {} does not have", owner.name))
}

/// Refuses selections that are not on this root type.
fn check_type_of_selections(selection_set: &Arc<dyn EngineSelectionSet>, root_type: &GraphQLObjectType) -> Outcome<()> {
    let type_name = selection_set.type_name();
    if root_type.name != type_name {
        return Err(subquery_failure(format!(
            "Cannot execute selections with type {type_name} on schema root type {}",
            root_type.name
        )));
    }
    Ok(())
}

/// An empty result for an object, which the request knows.
fn new_result(parameters: &ExecutionParameters, object_type: &GraphQLObjectType) -> ObjectEngineResult {
    let result = ObjectEngineResult::new(object_type.clone());
    parameters.request.add_result(&result);
    result
}

/// Starts to fetch the fields that the parameters select, and everything below them.
///
/// Operations can be within each other, and all of them together may need more than one stack.
fn start_fetching(parameters: Arc<ExecutionParameters>, mode: ExecutionMode) -> Value<()> {
    let scope = parameters.constants.scope.clone();
    scope.start_on_new_stack(async move { fetch_object(&parameters, mode)?.wait().await })
}

/// The arguments of a field in GraphQL syntax, each with a variable as its value. The values go into `variables`, under
/// names that are not taken yet.
fn arguments_as_variables(arguments: &JsonMap, variables: &mut JsonMap) -> Outcome<Vec<Node<ast::Argument>>> {
    let mut names: Vec<_> = arguments.keys().collect();
    names.sort();
    let mut syntax = Vec::new();
    for name in names {
        let mut variable = format!("__rfr_{name}");
        while variables.contains_key(&variable) {
            variable.push('_');
        }
        let value = Node::new(ast::Value::Variable(graphql_name(&variable)?));
        syntax.push(Node::new(ast::Argument { name: graphql_name(name)?, value }));
        variables.insert(variable, arguments[name].clone());
    }
    Ok(syntax)
}

/// The object that the resolver of a referenced field returned, or `None` for null.
fn object_of_reference(result: &FieldResolutionResult) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
    let source = &result.original_source;
    if source.is_null() {
        return result.missing.clone().map_or(Ok(None), Err);
    }
    as_object_data(source).map(Some).ok_or_else(|| {
        let message = format!("Expected object resolver to return EngineObjectData, found {source:?}");
        Error::message(message)
    })
}

/// A name in GraphQL syntax. Fails if the text is not one.
fn graphql_name(text: &str) -> Outcome<Name> {
    Name::new(text).map_err(|error| InvalidArgumentError(error.to_string()).into())
}

/// Whether the resolver that is at this place is that of a mutation.
fn is_in_mutation(parameters: &ExecutionParameters) -> bool {
    parameters.field.is_some() && is_mutation_or_subscription_field(parameters).unwrap_or(false)
}

/// A `SubqueryExecutionError` without a cause.
fn subquery_failure(message: impl Into<String>) -> Error {
    SubqueryExecutionError::new(message, None).into()
}

impl Engine for StandardEngine {
    fn schemas(&self) -> &Arc<SchemaRegistry> {
        &self.shared.schemas
    }
    fn execute(
        &self,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Outcome<EngineExecutionResult>> {
        self.execute_input(execution_input, incremental_execution).boxed()
    }
}

impl RuntimeEngine for StandardEngine {
    fn resolve_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        self.resolve_selections(parameters, selection_set, options, None).boxed()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        self.resolve_reference(parameters, root_field_path, arguments, selection_set, options).boxed()
    }
}
