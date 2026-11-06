mod builder_test;
mod cancellation_test;
mod document_provider_test;
mod execution_result_test;
mod schema_registry_test;
mod scoped_schema_test;
mod standard_viaduct_test;

use std::future::Future;
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Map, Value as JsonValue};
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::{EngineExecutionContext, ExecutionHandle};
use vd_engine_api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::execution_result::{EngineExecutionResult, ExecutionResult as EngineResult};
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use vd_engine_api::JsonMap;
use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_service_api::viaduct::Viaduct;
use vd_shared_bootstrap::execution_registry::{
    ExecutionRegistryConfigFile, FieldEntryConfig, InjectionStrategy, NodeEntryConfig,
};
use vd_shared_errors::throwable::{IllegalStateException, Throwable};
use vd_shared_utils::class_loader::{ClassLoader, EmbeddedClassLoader};

use crate::builder::Builder;
use crate::engine_registry::EngineRegistry;
use crate::schema_configuration::SchemaConfiguration;
use crate::schema_registry::SchemaRegistry;
use crate::standard_viaduct::StandardViaduct;

type Outcome<T> = Result<T, Throwable>;
type Context = Arc<dyn EngineExecutionContext>;

fn failure(message: &str) -> Throwable {
    IllegalStateException(message.into()).into()
}

/// What a resolver gets: its arguments and the context.
type Resolve = Arc<dyn Fn(JsonMap, Context) -> BoxFuture<'static, Outcome<EngineValue>> + Send + Sync>;

/// The resolvers of a module, by coordinates like `Query.field`.
#[derive(Clone, Default)]
struct Module {
    tenant_name: String,
    fields: Vec<(String, bool, Resolve)>,
}
impl Module {
    fn new(tenant_name: &str) -> Self {
        Self { tenant_name: tenant_name.into(), fields: vec![] }
    }
    fn field<F>(self, coordinate: &str, resolve: impl Fn(JsonMap, Context) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<EngineValue>> + Send + 'static,
    {
        self.add(coordinate, false, resolve)
    }
    fn selective_field<F>(
        self,
        coordinate: &str,
        resolve: impl Fn(JsonMap, Context) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = Outcome<EngineValue>> + Send + 'static,
    {
        self.add(coordinate, true, resolve)
    }
    fn add<F>(
        mut self,
        coordinate: &str,
        is_selective: bool,
        resolve: impl Fn(JsonMap, Context) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = Outcome<EngineValue>> + Send + 'static,
    {
        let resolve: Resolve = Arc::new(move |arguments, context| resolve(arguments, context).boxed());
        self.fields.push((coordinate.into(), is_selective, resolve));
        self
    }
    fn value(self, coordinate: &str, value: JsonValue) -> Self {
        self.field(coordinate, move |_, _| {
            let value = value.clone();
            async move { Ok(value.into()) }
        })
    }

    fn config(&self, injection_strategy: InjectionStrategy) -> ExecutionRegistryConfigFile {
        let entry = |(coordinate, is_selective, _): &(String, bool, Resolve)| {
            let (type_name, field_name) = coordinate.split_once('.').unwrap();
            FieldEntryConfig {
                type_name: type_name.into(),
                field_name: field_name.into(),
                is_batching: false,
                is_selective: *is_selective,
                attribution: "test".into(),
                object_selections: None,
                query_selections: None,
                tenant_api_data: Map::new(),
            }
        };
        ExecutionRegistryConfigFile {
            tenant_name: Some(self.tenant_name.clone()),
            api_name: Some("kotlin".into()),
            fields: self.fields.iter().map(entry).collect(),
            injection_strategy,
            ..ExecutionRegistryConfigFile::new("example.Executors")
        }
    }
    fn source(&self, injection_strategy: InjectionStrategy) -> ModuleConfigSource {
        let config = self.config(injection_strategy).to_json();
        ModuleConfigSource::from(InputStreamSource::from_string(config, &self.tenant_name)).unwrap()
    }
    fn code(&self) -> CodeRegistry {
        let module = self.clone();
        CodeRegistry::default()
            .with_executor_factory("example.Executors", move |_, _| Ok(Arc::new(module.clone()) as Arc<_>))
    }
    /// A service with only this module and only the base schema.
    fn builder(&self, sdl: &str) -> Builder {
        StandardViaduct::builder()
            .with_schema_configuration(SchemaConfiguration::from_sdl(sdl))
            .with_code(self.code())
            .with_module_config_sources(vec![self.source(InjectionStrategy::SE_DEFINED)])
            .with_tenant_module_injector_factory(Arc::new(SharedTenantModuleInjectorFactory::naive()))
    }
}
impl ExecutorFactory for Module {
    fn create_field_resolver_executor(
        &self,
        config_data: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Outcome<Arc<dyn FieldResolverExecutor>> {
        let id = format!("{}.{}", config_data.type_name, config_data.field_name);
        let (_, is_selective, resolve) = self.fields.iter().find(|(coordinate, ..)| *coordinate == id).unwrap();
        let metadata = ResolverMetadata::for_mock("test-resolver");
        Ok(Arc::new(TestResolver { id, metadata, is_selective: *is_selective, resolve: resolve.clone() }))
    }
    fn create_node_resolver_executor(
        &self,
        _: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Outcome<Arc<dyn NodeResolverExecutor>> {
        Err(failure("no nodes"))
    }
}

struct TestResolver {
    id: String,
    metadata: ResolverMetadata,
    is_selective: bool,
    resolve: Resolve,
}
impl FieldResolverExecutor for TestResolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_batching(&self) -> bool {
        false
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
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Context,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Outcome<FieldResults>> {
        async move {
            let mut results = FieldResults::default();
            for selector in selectors {
                let result = (self.resolve)(selector.arguments.clone(), context.clone()).await;
                results.insert(selector.clone(), result);
            }
            Ok(results)
        }
        .boxed()
    }
}

/// Resources with an index that lists some of them.
fn resources(index: &str, indexed: &[(&str, &str)], others: &[(&str, &str)]) -> Arc<dyn ClassLoader> {
    let mut paths: Vec<_> = indexed.iter().map(|(path, _)| *path).collect();
    paths.sort_unstable();
    let mut loader = EmbeddedClassLoader::new();
    loader.add(index, paths.join("\n").as_bytes());
    indexed.iter().chain(others).for_each(|(path, content)| _ = loader.add(*path, content.as_bytes()));
    Arc::new(loader)
}
fn no_resources() -> Arc<dyn ClassLoader> {
    Arc::new(EmbeddedClassLoader::new())
}

type Execute = Arc<dyn Fn(ExecutionInput, bool) -> BoxFuture<'static, Outcome<EngineExecutionResult>> + Send + Sync>;
struct FakeEngine {
    schema: EngineSchema,
    execute: Execute,
}
impl Engine for FakeEngine {
    fn schema(&self) -> &EngineSchema {
        &self.schema
    }
    fn execute(
        &self,
        input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Outcome<EngineExecutionResult>> {
        (self.execute)(input, incremental_execution)
    }
    fn resolve_selection_set<'a>(
        &'a self,
        _: &'a Arc<dyn ExecutionHandle>,
        _: &'a Arc<dyn EngineSelectionSet>,
        _: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Outcome<Arc<dyn SyncEngineObjectData>>> {
        unimplemented!()
    }
    fn resolve_root_field_reference<'a>(
        &'a self,
        _: &'a Arc<dyn ExecutionHandle>,
        _: &'a [String],
        _: &'a JsonMap,
        _: &'a Arc<dyn EngineSelectionSet>,
        _: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Outcome<Option<Arc<dyn EngineObjectData>>>> {
        unimplemented!()
    }
}
/// Executes all requests with this function. It gets whether the result can be incremental.
fn viaduct_over<F>(execute: impl Fn(ExecutionInput, bool) -> F + Send + Sync + 'static) -> StandardViaduct
where
    F: Future<Output = Outcome<EngineExecutionResult>> + Send + 'static,
{
    let execute: Execute = Arc::new(move |input, is_incremental| execute(input, is_incremental).boxed());
    let schemas = schemas(&SchemaConfiguration::from_sdl("extend type Query { test: String }")).unwrap();
    StandardViaduct::new(EngineRegistry::new(Arc::new(schemas), move |_, schema| {
        Arc::new(FakeEngine { schema, execute: execute.clone() })
    }))
}
fn schemas(configuration: &SchemaConfiguration) -> Outcome<SchemaRegistry> {
    SchemaRegistry::new(configuration, &no_resources())
}

fn complete(data: JsonValue) -> EngineExecutionResult {
    EngineExecutionResult::Complete(EngineResult::new(Some(map(data)), vec![]))
}
fn map(value: JsonValue) -> JsonMap {
    match value {
        JsonValue::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

async fn run_for(viaduct: &StandardViaduct, id: &SchemaId, query: &str) -> JsonValue {
    viaduct.execute(ExecutionInput::new(query), id).await.unwrap().to_specification().into()
}
async fn run(viaduct: &StandardViaduct, query: &str) -> JsonValue {
    run_for(viaduct, &SchemaId::Base, query).await
}
/// The response with only the messages of the errors.
async fn messages(viaduct: &StandardViaduct, id: &SchemaId, query: &str) -> Vec<String> {
    let result = viaduct.execute(ExecutionInput::new(query), id).await.unwrap();
    assert!(result.data().is_none(), "{:?}", result.data());
    result.errors().iter().map(|error| error.message.clone()).collect()
}

fn fields_of_query(schema: &EngineSchema) -> Vec<String> {
    schema.schema().get_object("Query").unwrap().fields.keys().map(ToString::to_string).collect()
}

/// The data of a response without errors.
fn data(data: JsonValue) -> JsonValue {
    json!({ "data": data })
}
