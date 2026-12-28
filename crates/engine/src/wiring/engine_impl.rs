//! The engine: it takes an operation through parsing, validation and execution, and executes
//! selections for resolvers.
//!
//! The work itself is in `runtime`. This module prepares the state of a request and the parameters of
//! each execution, and implements the `Engine` trait of `api` on top of that.
use std::sync::Arc;

use apollo_compiler::ast::{self, Document, OperationType as RootType, VariableDefinition};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::values_resolver::coerce_variable_values;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine::{Engine, OperationType};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::engine_value::EngineValue;
use crate::api::exceptions::SubqueryExecutionException;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::GraphQLError;
use crate::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::{ExecutionInput, JsonMap};
use crate::hashing::sha256_hash;
use crate::runtime::execution::check_waits::Awaited;
use crate::runtime::execution::context::{RequestState, RuntimeEngine};
use crate::runtime::execution::field_helpers::collect_fields;
use crate::runtime::execution::field_resolution_result::EngineResult;
use crate::runtime::execution::field_resolver::{
    fetch_object, is_mutation_or_subscription_field, resolve_shallow_field_result, ExecutionMode,
};
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters, PlanParameters};
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::execution::{execute, find_operation, OperationRequest};
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::tagged_metric::TaggedMetricInstrumentation;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::object_data::lazy::as_object_data;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::factory::{Parameters, QueryPlanFactory};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::select::EngineSelectionSetFactoryImpl;
use crate::wiring::document_provider::{check_introspections, parse_and_validate, PreparsedDocumentProvider};
use crate::wiring::engine_configuration::EngineConfiguration;

/// The result of an engine operation.
type Outcome<T> = Result<T, Throwable>;

/// Cheap to clone. Create it with an [`EngineFactory`](crate::wiring::engine_factory::EngineFactory).
#[derive(Clone)]
pub struct EngineImpl(Arc<Shared>);

/// What the clones of an engine share.
struct Shared {
    /// The settings and hooks.
    config: EngineConfiguration,
    /// The resolvers and checkers of all modules.
    dispatcher_registry: Arc<DispatcherRegistry>,
    /// The schema that clients see. Operations are validated against it.
    schema: EngineSchema,
    /// Parses and validates documents, and may cache them.
    document_provider: Arc<dyn PreparsedDocumentProvider>,
    /// The schema that operations are executed against.
    full_schema: FullSchema,
    /// Builds query plans, and may cache them.
    query_plan_factory: Arc<dyn QueryPlanFactory>,
    /// Creates selection sets on the full schema.
    selection_set_factory: Arc<dyn EngineSelectionSetFactory>,
    /// The configured instrumentation, and in it the one for metrics if there is a meter registry.
    instrumentation: Arc<dyn Instrumentation>,
}

/// A valid document of a client, ready to be executed.
pub(super) struct Operation {
    document: Arc<Document>,
    /// Whether it asks about the schema.
    is_introspective: bool,
}

impl EngineImpl {
    /// An engine for `schema`. If the configuration has a meter registry, the instrumentation for metrics runs within
    /// the configured one, so it does not measure that.
    pub(crate) fn new(
        config: EngineConfiguration,
        dispatcher_registry: Arc<DispatcherRegistry>,
        schema: EngineSchema,
        document_provider: Arc<dyn PreparsedDocumentProvider>,
        full_schema: FullSchema,
        query_plan_factory: Arc<dyn QueryPlanFactory>,
    ) -> Self {
        let selection_set_factory = Arc::new(EngineSelectionSetFactoryImpl::new((*full_schema).clone()));
        let metrics = config.meter_registry.clone().map(|meter_registry| {
            let metrics: Arc<dyn Instrumentation> = Arc::new(TaggedMetricInstrumentation::new(meter_registry));
            metrics
        });
        let instrumentations = [config.instrumentation.clone()].into_iter().chain(metrics);
        let instrumentation = ChainedInstrumentation::of(instrumentations.collect());
        Self(Arc::new(Shared {
            instrumentation,
            config,
            dispatcher_registry,
            schema,
            document_provider,
            full_schema,
            query_plan_factory,
            selection_set_factory,
        }))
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
        let shared = &self.0.instrumentation;
        Ok(shared.for_request(input)?.unwrap_or_else(|| shared.clone()))
    }

    /// Gets the validated document from the provider and executes it. Syntax errors, validation errors
    /// and introspection that is not allowed give a result without `data`. So does a subscription, unless
    /// `is_incremental` says that the caller can take several results.
    async fn execute_operation(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        is_incremental: bool,
    ) -> Outcome<EngineExecutionResult> {
        let shared = &self.0;
        let parse = |input: &ExecutionInput| parse_and_validate(&shared.schema, &shared.config.query_limits, input);
        let prepared = shared.document_provider.document(input, &parse);
        let mut errors = prepared.errors.to_vec();
        let failed = |errors| Ok(EngineExecutionResult::Complete(ExecutionResult::from_errors(errors)));
        let Some(document) = prepared.document else { return failed(errors) };
        let (is_introspective, error) = check_introspections(&document, input.operation_name());
        errors.extend(error);
        if !errors.is_empty() {
            return failed(errors);
        }

        let operation = Operation { document, is_introspective };
        let definition = find_operation(&operation.document, input.operation_name());
        if definition.is_ok_and(|definition| definition.operation_type == RootType::Subscription) {
            if !is_incremental {
                let message = "This is a subscription, and only one result can be returned here";
                return failed(vec![GraphQLError::new(message)]);
            }
            return self.start_subscription(input, instrumentation, operation).await;
        }
        self.execute_document(input, instrumentation, &operation, is_incremental, None).await
    }

    /// Executes an operation of a valid document. `subscription` says what to do if it is a subscription.
    pub(super) async fn execute_document(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: &Operation,
        is_incremental: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Outcome<EngineExecutionResult> {
        let shared = &self.0;
        execute(OperationRequest {
            request: self.request_state(
                input,
                instrumentation,
                operation.is_introspective,
                is_incremental,
                subscription,
            ),
            query: input.operation_text().into(),
            document: operation.document.clone(),
            operation_name: input.operation_name().map(str::to_owned),
            variables: input.variables().clone(),
            root: EngineValue::Null,
            plan_factory: shared.query_plan_factory.clone(),
            exception_handler: shared.config.data_fetcher_exception_handler.clone(),
        })
        .await
    }

    /// The state that all parts of one request share. An introspective operation runs against the
    /// schema of the client, and any other against the full schema.
    fn request_state(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        is_introspective: bool,
        incremental_execution_enabled: bool,
        subscription: Option<Arc<SubscriptionStep>>,
    ) -> Arc<RequestState> {
        let Shared { config, dispatcher_registry, schema, full_schema, selection_set_factory, .. } = &*self.0;
        Arc::new(RequestState {
            full_schema: full_schema.clone(),
            scoped_schema: schema.clone(),
            // Questions about the schema get the answers that this client may see.
            active_schema: if is_introspective { schema.clone() } else { (**full_schema).clone() },
            request_context: input.request_context().cloned(),
            selection_set_factory: selection_set_factory.clone(),
            dispatcher_registry: dispatcher_registry.clone(),
            instrumentation: instrumentation.clone(),
            missing_field_reporter: config.resolver_error_reporter.clone(),
            missing_field_errors_enabled: config.missing_field_errors_enabled,
            incremental_execution_enabled,
            subscription,
            engine: Arc::new(RequestEngine { engine: self.clone(), as_engine: Arc::new(self.clone()) }),
            max_argument_bytes: config.query_limits.max_argument_bytes,
            timeout: config.request_timeout,
            global_id_codec: config.global_id_codec.clone(),
            caches: Default::default(),
            #[cfg(test)]
            probe: config.probe.clone(),
        })
    }

    /// The query or mutation type of the full schema. Fails with a `SubqueryExecutionException` if the
    /// schema has none.
    fn root_type(&self, operation_type: OperationType) -> Outcome<&GraphQLObjectType> {
        let (root, name) = match operation_type {
            OperationType::Query => (RootType::Query, "query"),
            OperationType::Mutation => (RootType::Mutation, "mutation"),
        };
        let schema = self.0.full_schema.schema();
        let object_type = schema.root_operation(root).and_then(|root| schema.get_object(root));
        object_type.ok_or_else(|| subquery_failure(format!("Schema does not have a {name} type")))
    }

    /// Executes selections on a root type for a resolver and reads the result.
    ///
    /// With `target`, the fields are resolved into that result, where others may wait for the same
    /// fields. Without it they get a new result. The fields of a mutation run one after the other, and
    /// what they require of the query type goes into a query result of their own.
    ///
    /// Fails with a `SubqueryExecutionException` if the selections are not on the root type, or if the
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
        let type_name = selection_set.type_name();
        if root_type.name != type_name {
            return Err(subquery_failure(format!(
                "Cannot execute selections with type {type_name} on schema root type {}",
                root_type.name
            )));
        }
        let parameters = &parameters.for_operation()?;
        let new_result = |object_type: &GraphQLObjectType| {
            let result = ObjectEngineResult::new(object_type.clone());
            parameters.request.add_result(&result);
            result
        };
        let is_shared = target.is_some();
        // The resolver of a mutation can read, change something and read again.
        if !is_shared && operation_type == OperationType::Query && is_in_mutation(parameters) {
            parameters.request.forget_loaded();
        }
        let root_result = target.cloned().unwrap_or_else(|| new_result(root_type));
        // What the fields of a mutation require of the query type is not shared with the request,
        // nor with other mutations.
        let (query_result, mode, name) = match operation_type {
            OperationType::Query => (root_result.clone(), ExecutionMode::Normal, "query"),
            OperationType::Mutation => {
                (new_result(self.root_type(OperationType::Query)?), ExecutionMode::Serial, "mutation")
            }
        };
        let target = ChildQueryPlanTarget::IsolatedRootResults { root_result: root_result.clone(), query_result };
        let child = self.parameters_for(parameters, selection_set, options.attribution, target)?;
        // Operations can be within each other, and all of them together may need more than one stack.
        let fetch = |child: Arc<ExecutionParameters>| {
            let scope = child.scope().clone();
            scope.start_on_new_stack(async move { fetch_object(&child, mode)?.wait().await })
        };
        let fetched = if is_shared {
            // Others may wait for the same fields.
            fetch(child).wait().await
        } else {
            if operation_type == OperationType::Mutation {
                child.scope().wait_for_cancelled_parts().await;
            }
            let scope = child.scope().clone();
            scope.run_part(|part| fetch(child.in_scope(part)).wait()).await
        };
        fetched.map_err(SubqueryExecutionException::field_resolution_failed)?;

        let error_message =
            format!("add it to the selection set provided to Context.{name}() in order to access it from the result");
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
            let plan = self.0.query_plan_factory.build_from_selections(
                &self.plan_parameters(),
                &**selection_set,
                Some(attribution),
                &FragmentDefinitions::default(),
            )?;
            parent.for_child_plan(&plan, Arc::new(selection_set.variables()?), target)
        };
        build().map_err(|failure| SubqueryExecutionException::query_plan_build_failed(failure).into())
    }

    /// The parameters for planning the selections of resolvers, against the full schema.
    fn plan_parameters(&self) -> Parameters {
        let registry = self.0.dispatcher_registry.clone();
        Parameters {
            dispatcher_registry: registry.clone(),
            ..Parameters::new("", (*self.0.full_schema).clone(), registry)
        }
    }

    /// Resolves a root field reference: first the namespaces on the path, then the field itself, with
    /// the arguments passed as variables. Returns what the resolver of the field returned, or `None`
    /// for null. The selections are printed into the field for the resolver to look at.
    ///
    /// Fails for an empty path, and if the resolver returned something that is not an object.
    async fn resolve_reference(
        &self,
        parent: &Arc<ExecutionParameters>,
        path: &[String],
        arguments: &JsonMap,
        selection_set: &Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
        let Some((field_name, namespaces)) = path.split_last() else {
            return Err(IllegalArgumentException("rootFieldPath must not be empty".into()).into());
        };
        let caller_override = options.caller.or_else(|| parent.plan.caller_override.clone());
        let place = parent;
        let parent = parent.for_operation()?;
        let parent = parent.with_plan(PlanParameters { caller_override, ..PlanParameters::clone(&parent.plan) });
        let query_engine_result = parent.request.query_result_of_references(&parent.plan.query_engine_result, path);
        let parent = parent.with_plan(PlanParameters { query_engine_result, ..PlanParameters::clone(&parent.plan) });
        let owner = self.resolve_namespaces(&parent, namespaces, &options.attribution).await?;

        let arguments = self.coerce_arguments(&owner.object_type().name, field_name, arguments)?;
        let mut variables = selection_set.variables()?;
        let mut names: Vec<_> = arguments.keys().collect();
        names.sort();
        let name = |name: &str| Name::new(name).map_err(|error| IllegalArgumentException(error.to_string()));
        let mut syntax = Vec::new();
        for argument in names {
            let mut variable = format!("__rfr_{argument}");
            while variables.contains_key(&variable) {
                variable.push('_');
            }
            let value = Node::new(ast::Value::Variable(name(&variable)?));
            syntax.push(Node::new(ast::Argument { name: name(argument)?, value }));
            variables.insert(variable, arguments[argument].clone());
        }
        // The resolver may look at the selections, but they are not resolved here. They have values of the client, so
        // they must not be printed and parsed again.
        let selections = selection_set.to_executable_selection_set()?;
        let printed: Vec<_> =
            selections.iter().map(|selection| selection.serialize().no_indent().to_string()).collect();
        let field = ast::Field {
            alias: Some(name(&format!("_rfr_{}", sha256_hash(printed.join(" "))))?),
            name: name(field_name)?,
            arguments: syntax,
            directives: Default::default(),
            selection_set: selections,
        };
        let owner_type = owner.object_type().clone();
        let field = ParsedSelections {
            selections: vec![ast::Selection::Field(Node::new(field))],
            ..ParsedSelections::empty(owner_type.name.as_str())
        };
        let field = self.0.selection_set_factory.from_parsed(field, variables)?;

        let target = ChildQueryPlanTarget::ExplicitObjectResult(owner);
        let object_parameters = self.parameters_for(&parent, &field, options.attribution, target)?;
        let collected = collect_fields(&owner_type, &object_parameters)?;
        let mut fields = collected.fields.values();
        let (Some(field), None) = (fields.next(), fields.next()) else {
            let message = format!("Expected a single field for the root field reference `{field_name}`");
            return Err(IllegalArgumentException(message).into());
        };
        let field_parameters = object_parameters.for_field(&owner_type, field)?;
        let mut waiting = Awaited::reference_around(place)?;
        if place.field.is_some() {
            waiting.push(Awaited::value(place)?);
        }
        let waits = &place.request.caches.check_waits;
        let _waiting = waits.wait(waiting, Awaited::check(&field_parameters)?)?;
        // The value can be another reference, so this needs a new stack as well.
        let (scope, field) = (field_parameters.scope().clone(), field.clone());
        let resolved = async move { resolve_shallow_field_result(&field_parameters, &field).await };
        let result = scope.start_on_new_stack(resolved).wait().await?;
        let source = &result.original_source;
        if source.is_null() {
            return result.missing.clone().map_or(Ok(None), Err);
        }
        as_object_data(source).map(Some).ok_or_else(|| {
            let message = format!("Expected object resolver to return EngineObjectData, found {source:?}");
            IllegalStateException(message).into()
        })
    }

    /// The arguments of a field as if they came from a client: input fields that were left out get their default values.
    ///
    /// An argument that does not exist, or a null, is refused where the field is executed.
    fn coerce_arguments(&self, type_name: &str, field_name: &str, arguments: &JsonMap) -> Outcome<JsonMap> {
        let schema = self.0.full_schema.schema();
        let Ok(field) = schema.type_field(type_name, field_name) else { return Ok(arguments.clone()) };
        let has_value = |name: &str| arguments.get(name).is_some_and(|value| !value.is_null());
        let given = field.arguments.iter().filter(|argument| has_value(&argument.name));
        let definitions: Vec<_> = given
            .map(|argument| VariableDefinition {
                name: argument.name.clone(),
                ty: argument.ty.clone(),
                default_value: None,
                directives: Default::default(),
            })
            .collect();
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
        let selections = path.iter().rev().fold("__typename".to_owned(), |below, name| format!("{name} {{ {below} }}"));
        let query_type = &self.root_type(OperationType::Query)?.name;
        let selections = self.0.selection_set_factory.from_text(query_type, &selections, JsonMap::new())?;
        let options = ResolveSelectionSetOptions { attribution: attribution.clone(), ..Default::default() };
        self.resolve_selections(parameters, &selections, options, Some(&current)).await?;
        for name in path {
            let key = Name::new(name).map_err(|e| IllegalArgumentException(e.to_string()))?;
            let result = current.fetch_for_resolver(&Key::new(key, None, JsonMap::new()), None).await?;
            let EngineResult::Object(namespace) = &result.engine_result else {
                let message = format!("Root field reference namespace `{name}` did not resolve to an object");
                return Err(subquery_failure(message));
            };
            current = namespace.clone();
        }
        Ok(current)
    }
}

/// Whether the resolver that is at this place is that of a mutation.
fn is_in_mutation(parameters: &ExecutionParameters) -> bool {
    parameters.field.is_some() && is_mutation_or_subscription_field(parameters).unwrap_or(false)
}

/// A `SubqueryExecutionException` without a cause.
fn subquery_failure(message: impl Into<String>) -> Throwable {
    SubqueryExecutionException::new(message, None).into()
}

impl Engine for EngineImpl {
    fn schema(&self) -> &EngineSchema {
        &self.0.schema
    }
    fn execute(
        &self,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Outcome<EngineExecutionResult>> {
        self.execute_input(execution_input, incremental_execution).boxed()
    }
    fn resolve_selection_set<'a>(
        &'a self,
        execution_handle: &'a Arc<dyn ExecutionHandle>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        async move {
            let parameters = ExecutionParameters::from_handle(execution_handle)?;
            self.resolve_selections(&parameters, selection_set, options, None).await
        }
        .boxed()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        execution_handle: &'a Arc<dyn ExecutionHandle>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        async move {
            let parameters = ExecutionParameters::from_handle(execution_handle)?;
            self.resolve_reference(&parameters, root_field_path, arguments, selection_set, options).await
        }
        .boxed()
    }
}

/// The engine as the parts of one request see it.
struct RequestEngine {
    /// The engine, for the methods that take execution parameters.
    engine: EngineImpl,
    /// The same engine as a trait object, which execution contexts hand out.
    as_engine: Arc<dyn Engine>,
}
impl RuntimeEngine for RequestEngine {
    fn as_engine(&self) -> &Arc<dyn Engine> {
        &self.as_engine
    }
    fn resolve_selection_set<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        self.engine.resolve_selections(parameters, selection_set, options, None).boxed()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        parameters: &'a Arc<ExecutionParameters>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        self.engine.resolve_reference(parameters, root_field_path, arguments, selection_set, options).boxed()
    }
}
