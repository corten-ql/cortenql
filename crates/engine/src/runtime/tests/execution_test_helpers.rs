//! Executes operations with data fetchers, resolvers and checkers made of closures.
//! Kotlin: `ExecutionTestHelpers`.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use apollo_compiler::ast::Document;
use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};
use tokio::sync::SetOnce;

use super::mock_registry::MockRegistry;
use super::{map, plain_schema};
use crate::api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use crate::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use crate::api::engine::Engine;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_schema::FullSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::{ErrorReporter, NoopErrorReporter};
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use crate::api::global_id_codec_default::GlobalIDCodecDefault;
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use crate::api::options::{CompleteSelectionSetOptions, ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::{DefaultResolverInstrumentation, ResolverInstrumentationContext};
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;
use crate::runtime::execution::context::{RequestState, RuntimeEngine};
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::{execute, OperationRequest};
use crate::runtime::instrumentation::{Instrumentation, NoInstrumentation, Observation};
use crate::runtime::query_plan::factory::{DefaultQueryPlanFactory, DocumentKey, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::runtime::resolvers::dispatcher::{CheckerDispatcherImpl, DispatcherRegistry};
use crate::runtime::resolvers::exception_handler::{DataFetcherExceptionHandler, SimpleDataFetcherExceptionHandler};
use crate::runtime::resolvers::loaders::{FieldResolverDispatcherImpl, NodeResolverDispatcherImpl};
use crate::runtime::select::EngineSelectionSetFactoryImpl;
use crate::runtime::value::{Outcome, Value};

pub type Fetched = Outcome<Value<EngineValue>>;
type Fetcher = Arc<dyn Fn(&Arc<DataFetchingEnvironment>) -> Fetched + Send + Sync>;

pub fn value(value: JsonValue) -> Fetched {
    Ok(Value::Ready(value.into()))
}
/// A result that a test sets while something waits for it. Clones share it.
#[derive(Clone)]
pub struct Signal<T>(Arc<SetOnce<Outcome<T>>>);
impl<T> Default for Signal<T> {
    fn default() -> Self {
        Self(Arc::new(SetOnce::new()))
    }
}
impl<T: Clone + Send + Sync + 'static> Signal<T> {
    /// Sets the result, unless it is set.
    pub fn set(&self, result: Outcome<T>) {
        let _ = self.0.set(result);
    }
    pub fn is_set(&self) -> bool {
        self.0.initialized()
    }
    /// The result, which is always pending at first.
    pub fn value(&self) -> Value<T> {
        let result = self.0.clone();
        Value::pending(async move { result.wait().await.clone() })
    }
}
pub fn error(message: &str) -> Throwable {
    IllegalStateException(message.into()).into()
}

/// Everything that an execution needs. The fields can be changed directly.
pub struct Setup {
    sdl: String,
    fetchers: HashMap<(String, String), Fetcher>,
    pub registry: DispatcherRegistry,
    /// Replaces the required selections of the registry.
    pub required: Option<Arc<MockRegistry>>,
    pub instrumentation: Arc<dyn Instrumentation>,
    pub variables: JsonValue,
    pub operation_name: Option<String>,
    pub root: JsonValue,
    pub is_introspection_disabled: bool,
    pub exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    pub missing_field_reporter: Arc<dyn ErrorReporter>,
    pub missing_field_errors_enabled: bool,
    /// The state of the last request.
    pub last_request: Mutex<Option<Arc<RequestState>>>,
}

impl Setup {
    pub fn new(sdl: &str) -> Self {
        Self {
            sdl: sdl.into(),
            fetchers: HashMap::new(),
            registry: DispatcherRegistry::default(),
            required: None,
            instrumentation: Arc::new(NoInstrumentation),
            variables: json!({}),
            operation_name: None,
            root: json!({}),
            is_introspection_disabled: false,
            exception_handler: Arc::new(SimpleDataFetcherExceptionHandler),
            missing_field_reporter: Arc::new(NoopErrorReporter),
            missing_field_errors_enabled: false,
            last_request: Mutex::default(),
        }
    }
    /// The coordinate is like `Type.field`.
    pub fn fetch(
        mut self,
        coordinate: &str,
        fetcher: impl Fn(&Arc<DataFetchingEnvironment>) -> Fetched + Send + Sync + 'static,
    ) -> Self {
        self.fetchers.insert(split(coordinate), Arc::new(fetcher));
        self
    }
    pub fn fetch_value(self, coordinate: &str, json: JsonValue) -> Self {
        self.fetch(coordinate, move |_| value(json.clone()))
    }
    pub fn required(mut self, required: MockRegistry) -> Self {
        self.required = Some(Arc::new(required));
        self
    }
    pub fn field_checker(mut self, coordinate: &str, checker: TestChecker) -> Self {
        let checker = Arc::new(CheckerDispatcherImpl::new(Arc::new(checker)));
        self.registry.field_checkers.insert(split(coordinate), checker);
        self
    }
    pub fn type_checker(mut self, type_name: &str, checker: TestChecker) -> Self {
        let checker = Arc::new(CheckerDispatcherImpl::new(Arc::new(checker)));
        self.registry.type_checkers.insert(type_name.into(), checker);
        self
    }
    pub fn resolver(mut self, coordinate: &str, resolver: TestResolver) -> Self {
        let metadata = ResolverMetadata::for_mock(coordinate);
        let resolver = TestResolver { id: coordinate.into(), metadata, ..resolver };
        let dispatcher = Arc::new(FieldResolverDispatcherImpl::new(Arc::new(resolver)).unwrap());
        self.registry.field_resolvers.insert(split(coordinate), dispatcher);
        self
    }
    pub fn node_resolver(mut self, resolver: TestNodeResolver) -> Self {
        let name = resolver.type_name.clone();
        self.registry.node_resolvers.insert(name, Arc::new(NodeResolverDispatcherImpl::new(Arc::new(resolver))));
        self
    }

    /// Starts an execution. It must be done in time.
    pub fn start(self, query: &str) -> tokio::task::JoinHandle<Outcome<ExecutionResult>> {
        let query = query.to_owned();
        tokio::spawn(async move { self.try_run(&query).await })
    }
    pub async fn run(&self, query: &str) -> ExecutionResult {
        self.try_run(query).await.unwrap()
    }
    /// The data, if there are no errors.
    pub async fn data(&self, query: &str) -> JsonValue {
        let result = self.run(query).await;
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        data(&result)
    }
    pub fn request_state(&self) -> Arc<RequestState> {
        let schema = plain_schema(&self.sdl);
        let engine: Arc<dyn Engine> = Arc::new(NoEngine);
        Arc::new(RequestState {
            full_schema: FullSchema::from(schema.clone()),
            scoped_schema: schema.clone(),
            active_schema: schema.clone(),
            request_context: None,
            selection_set_factory: Arc::new(EngineSelectionSetFactoryImpl::new(schema)),
            dispatcher_registry: Arc::new(DispatcherRegistry {
                field_resolvers: self.registry.field_resolvers.clone(),
                node_resolvers: self.registry.node_resolvers.clone(),
                field_checkers: self.registry.field_checkers.clone(),
                type_checkers: self.registry.type_checkers.clone(),
            }),
            resolver_instrumentation: Arc::new(DefaultResolverInstrumentation),
            missing_field_reporter: self.missing_field_reporter.clone(),
            missing_field_errors_enabled: self.missing_field_errors_enabled,
            incremental_execution_enabled: false,
            mat: Default::default(),
            engine: Arc::new(TestEngine(engine)),
            global_id_codec: Arc::new(GlobalIDCodecDefault),
            caches: Default::default(),
        })
    }
    pub async fn try_run(&self, query: &str) -> Outcome<ExecutionResult> {
        let request = self.request_state();
        *self.last_request.lock().unwrap() = Some(request.clone());
        let operation = OperationRequest {
            request,
            query: query.into(),
            document: Arc::new(Document::parse(query, "query.graphql").unwrap()),
            operation_name: self.operation_name.clone(),
            variables: map(self.variables.clone()),
            root: self.root.clone().into(),
            local_context: Default::default(),
            is_introspection_disabled: self.is_introspection_disabled,
            use_plan_cache: false,
            plan_factory: Arc::new(TestPlanFactory(self.required.clone())),
            instrumentation: Arc::new(WithFetchers {
                fetchers: self.fetchers.clone(),
                inner: self.instrumentation.clone(),
            }),
            exception_handler: self.exception_handler.clone(),
        };
        let result = tokio::time::timeout(Duration::from_secs(10), execute(operation)).await;
        match result.expect("the execution hangs")? {
            EngineExecutionResult::Complete(result) => Ok(result),
            EngineExecutionResult::Incremental(_) => panic!("expected a complete result"),
        }
    }
}

fn split(coordinate: &str) -> (String, String) {
    let (type_name, field_name) = coordinate.split_once('.').unwrap();
    (type_name.into(), field_name.into())
}

/// The data of the response, or null.
pub fn data(result: &ExecutionResult) -> JsonValue {
    result.data.clone().map_or(JsonValue::Null, JsonValue::Object)
}
/// The path and message of each error, like `/a/0/b: message`.
pub fn errors(result: &ExecutionResult) -> Vec<String> {
    let path = |path: &Option<crate::api::result_path::ResultPath>| path.as_ref().map(ToString::to_string);
    result.errors.iter().map(|e| format!("{}: {}", path(&e.path).unwrap_or_default(), e.message)).collect()
}

type Check = Arc<
    dyn Fn(JsonMap, IndexMap<String, Arc<dyn SyncEngineObjectData>>) -> BoxFuture<'static, Outcome<CheckerResult>>
        + Send
        + Sync,
>;
pub struct TestChecker {
    required: CheckerSelectionSets,
    check: Check,
}
impl TestChecker {
    pub fn new(
        check: impl Fn(JsonMap, IndexMap<String, Arc<dyn SyncEngineObjectData>>) -> Outcome<CheckerResult>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        let check: Check = Arc::new(move |arguments, data| futures_util::future::ready(check(arguments, data)).boxed());
        Self { required: Default::default(), check }
    }
    pub fn denying(message: &str) -> Self {
        let failure = error(message);
        Self::new(move |_, _| Ok(denied(&failure)))
    }
    pub fn requiring(mut self, key: &str, type_name: &str, selections: &str) -> Self {
        self.required.insert(key.into(), Some(required(type_name, selections, true)));
        self
    }
    pub fn requiring_set(mut self, key: &str, required: RequiredSelectionSet) -> Self {
        self.required.insert(key.into(), Some(Arc::new(required)));
        self
    }
}
impl CheckerExecutor for TestChecker {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        _context: &'a Arc<dyn EngineExecutionContext>,
        _checker_type: CheckerType,
    ) -> BoxFuture<'a, Outcome<CheckerResult>> {
        (self.check)(arguments.clone(), object_data.clone())
    }
}

struct Denied(Throwable);
impl CheckerError for Denied {
    fn error(&self) -> Throwable {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, _context: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, _field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        self
    }
}
pub fn denied(failure: &Throwable) -> CheckerResult {
    CheckerResult::Error(Arc::new(Denied(failure.clone())))
}

pub fn required(type_name: &str, selections: &str, for_checker: bool) -> Arc<RequiredSelectionSet> {
    let selections = parse_selections(type_name, selections).unwrap();
    Arc::new(RequiredSelectionSet::new(selections, vec![], for_checker).unwrap())
}

type Resolve = Arc<
    dyn Fn(Vec<Arc<FieldSelector>>, Arc<dyn EngineExecutionContext>) -> BoxFuture<'static, Outcome<FieldResults>>
        + Send
        + Sync,
>;
pub struct TestResolver {
    id: String,
    metadata: ResolverMetadata,
    pub object_selections: Option<Arc<RequiredSelectionSet>>,
    pub query_selections: Option<Arc<RequiredSelectionSet>>,
    pub is_batching: bool,
    pub is_selective: bool,
    resolve: Resolve,
}
impl TestResolver {
    fn from_batch(is_batching: bool, resolve: Resolve) -> Self {
        Self {
            id: String::new(),
            metadata: ResolverMetadata::for_mock(""),
            object_selections: None,
            query_selections: None,
            is_batching,
            is_selective: false,
            resolve,
        }
    }
    /// Resolves one field at a time.
    pub fn new<F>(
        resolve: impl Fn(Arc<FieldSelector>, Arc<dyn EngineExecutionContext>) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: std::future::Future<Output = Outcome<EngineValue>> + Send + 'static,
    {
        let resolve = Arc::new(resolve);
        Self::from_batch(
            false,
            Arc::new(move |selectors, context| {
                let resolve = resolve.clone();
                async move {
                    let mut results = FieldResults::default();
                    for selector in selectors {
                        results.insert(selector.clone(), resolve(selector, context.clone()).await);
                    }
                    Ok(results)
                }
                .boxed()
            }),
        )
    }
    pub fn batching(
        resolve: impl Fn(Vec<Arc<FieldSelector>>) -> Vec<Outcome<EngineValue>> + Send + Sync + 'static,
    ) -> Self {
        let resolve = move |selectors: Vec<Arc<FieldSelector>>, _| {
            let values = resolve(selectors.clone());
            futures_util::future::ready(Ok(selectors.into_iter().zip(values).collect())).boxed()
        };
        Self::from_batch(true, Arc::new(resolve))
    }
    pub fn on_object(mut self, type_name: &str, selections: &str) -> Self {
        self.object_selections = Some(required(type_name, selections, false));
        self
    }
    pub fn on_query(mut self, selections: &str) -> Self {
        self.query_selections = Some(required("Query", selections, false));
        self
    }
}
impl FieldResolverExecutor for TestResolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.object_selections.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.query_selections.as_ref()
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolver_id(&self) -> &str {
        &self.id
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.is_batching
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Arc<dyn EngineExecutionContext>,
        _instrumentation_context: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Outcome<FieldResults>> {
        (self.resolve)(selectors.to_vec(), context.clone())
    }
}

type ResolveNodes = Arc<dyn Fn(&[NodeSelector]) -> Vec<Outcome<Arc<dyn EngineObjectData>>> + Send + Sync>;
pub struct TestNodeResolver {
    type_name: String,
    metadata: ResolverMetadata,
    resolve: ResolveNodes,
}
impl TestNodeResolver {
    pub fn batching(
        type_name: &str,
        resolve: impl Fn(&[NodeSelector]) -> Vec<Outcome<Arc<dyn EngineObjectData>>> + Send + Sync + 'static,
    ) -> Self {
        let metadata = ResolverMetadata::for_mock(type_name);
        Self { type_name: type_name.into(), metadata, resolve: Arc::new(resolve) }
    }
}
impl NodeResolverExecutor for TestNodeResolver {
    fn type_name(&self) -> &str {
        &self.type_name
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        true
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        _context: &'a Arc<dyn EngineExecutionContext>,
        _instrumentation_context: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Outcome<NodeResults>> {
        let values = (self.resolve)(selectors);
        futures_util::future::ready(Ok(selectors.iter().cloned().zip(values).collect())).boxed()
    }
}

/// Upstream, the data fetchers of tests are part of the schema.
struct WithFetchers {
    fetchers: HashMap<(String, String), Fetcher>,
    inner: Arc<dyn Instrumentation>,
}
struct TestFetcher(Fetcher);
impl DataFetcher for TestFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Fetched {
        (self.0)(environment)
    }
}
impl Instrumentation for WithFetchers {
    fn begin_fetch_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        self.inner.begin_fetch_object(parameters)
    }
    fn begin_complete_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.inner.begin_complete_object(parameters)
    }
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.inner.begin_field_execution(parameters)
    }
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        self.inner.begin_field_fetching(environment)
    }
    fn begin_field_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.inner.begin_field_completion(parameters)
    }
    fn instrument_data_fetcher(
        &self,
        fetcher: Arc<dyn DataFetcher>,
        environment: &Arc<DataFetchingEnvironment>,
    ) -> Outcome<Arc<dyn DataFetcher>> {
        let object_type = environment.parameters.current_object_engine_result.object_type().name.to_string();
        let coordinate = (object_type, environment.field.field_name().to_string());
        let own = self.fetchers.get(&coordinate).cloned();
        let fetcher = own.map_or(fetcher, |own| Arc::new(TestFetcher(own)) as Arc<dyn DataFetcher>);
        self.inner.instrument_data_fetcher(fetcher, environment)
    }
}

/// Uses other required selections than the dispatchers have.
struct TestPlanFactory(Option<Arc<MockRegistry>>);
impl TestPlanFactory {
    fn parameters(&self, parameters: &Parameters) -> Parameters {
        let registry = match &self.0 {
            Some(required) => required.clone(),
            None => parameters.registry.clone(),
        };
        Parameters {
            dispatcher_registry: parameters.dispatcher_registry.clone(),
            execution_condition: parameters.execution_condition.clone(),
            ..Parameters::new(&parameters.query, parameters.schema.clone(), registry)
        }
    }
}
impl QueryPlanFactory for TestPlanFactory {
    fn build(
        &self,
        parameters: &Parameters,
        document: &Document,
        document_key: Option<DocumentKey>,
        attribution: Option<ExecutionAttribution>,
        use_cache: bool,
    ) -> Outcome<Arc<QueryPlan>> {
        let parameters = self.parameters(parameters);
        DefaultQueryPlanFactory.build(&parameters, document, document_key, attribution, use_cache)
    }
    fn build_from_parsed_selections(
        &self,
        parameters: &Parameters,
        selections: &ParsedSelections,
        attribution: Option<ExecutionAttribution>,
        execution_condition: Arc<dyn QueryPlanExecutionCondition>,
    ) -> Outcome<Arc<QueryPlan>> {
        let parameters = self.parameters(parameters);
        DefaultQueryPlanFactory.build_from_parsed_selections(&parameters, selections, attribution, execution_condition)
    }
    fn build_from_required_selection_set(
        &self,
        parameters: &Parameters,
        required: &RequiredSelectionSet,
    ) -> Outcome<Arc<QueryPlan>> {
        DefaultQueryPlanFactory.build_from_required_selection_set(&self.parameters(parameters), required)
    }
}

/// Operations within operations are not part of the runtime.
struct NoEngine;
impl Engine for NoEngine {
    fn schema(&self) -> &crate::api::engine_schema::EngineSchema {
        unimplemented!()
    }
    fn execute(
        &self,
        _input: crate::api::ExecutionInput,
        _incremental_execution: bool,
    ) -> BoxFuture<'_, Outcome<EngineExecutionResult>> {
        unimplemented!()
    }
    fn resolve_selection_set<'a>(
        &'a self,
        _handle: &'a Arc<dyn crate::api::engine_execution_context::ExecutionHandle>,
        _selection_set: &'a Arc<dyn EngineSelectionSet>,
        _options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        unimplemented!()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        _handle: &'a Arc<dyn crate::api::engine_execution_context::ExecutionHandle>,
        _path: &'a [String],
        _arguments: &'a JsonMap,
        _selection_set: &'a Arc<dyn EngineSelectionSet>,
        _options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        unimplemented!()
    }
}
struct TestEngine(Arc<dyn Engine>);
impl RuntimeEngine for TestEngine {
    fn as_engine(&self) -> &Arc<dyn Engine> {
        &self.0
    }
    fn resolve_selection_set<'a>(
        &'a self,
        _parameters: &'a Arc<ExecutionParameters>,
        _selection_set: &'a Arc<dyn EngineSelectionSet>,
        _options: ResolveSelectionSetOptions,
        _instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        unimplemented!()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        _parameters: &'a Arc<ExecutionParameters>,
        _path: &'a [String],
        _arguments: &'a JsonMap,
        _selection_set: &'a Arc<dyn EngineSelectionSet>,
        _options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        futures_util::future::ready(Ok(None)).boxed()
    }
    fn complete_selection_set<'a>(
        &'a self,
        _parameters: &'a Arc<ExecutionParameters>,
        _selection_set: &'a Arc<RequiredSelectionSet>,
        _target: Option<ObjectEngineResult>,
        _arguments: &'a JsonMap,
        _options: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<ExecutionResult>> {
        unimplemented!()
    }
}
