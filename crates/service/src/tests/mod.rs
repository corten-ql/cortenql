mod builder_test;
mod cancellation_test;
mod document_provider_test;
mod execution_result_test;
mod graphiql_html_test;
mod schema_registry_test;
mod scoped_schema_test;
mod standard_viaduct_test;

use std::future::Future;
use std::sync::Arc;

use crate::api::viaduct::Viaduct;
use cortenql_engine::api::engine::Engine;
use cortenql_engine::api::engine_execution_context::{EngineExecutionContext, ExecutionHandle};
use cortenql_engine::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::engine_selection_set::EngineSelectionSet;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::execution_input::ExecutionInput;
use cortenql_engine::api::execution_result::{EngineExecutionResult, ExecutionResult as EngineResult};
use cortenql_engine::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use cortenql_engine::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use cortenql_engine::api::required_selection_set::RequiredSelectionSet;
use cortenql_engine::api::resolver_instrumentation::ResolverInstrumentationContext;
use cortenql_engine::api::resolver_metadata::ResolverMetadata;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_engine::api::JsonMap;
use cortenql_engine::runtime::tenant_loading::module_resolvers::ModuleResolvers;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};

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

    /// The resolvers, as the service gets them.
    fn resolvers(&self) -> ModuleResolvers {
        self.fields.iter().fold(
            ModuleResolvers::new(&self.tenant_name),
            |module, (coordinate, is_selective, resolve)| {
                let (type_name, field_name) = coordinate.split_once('.').unwrap();
                let id = coordinate.clone();
                let (is_selective, resolve) = (*is_selective, resolve.clone());
                module.with_field(
                    type_name,
                    field_name,
                    Arc::new(move || {
                        let (id, resolve) = (id.clone(), resolve.clone());
                        let metadata = ResolverMetadata::for_mock("test-resolver");
                        Ok(Arc::new(TestResolver { id, metadata, is_selective, resolve }) as _)
                    }),
                )
            },
        )
    }
    /// A service with only this module and only the base schema.
    fn builder(&self, sdl: &str) -> Builder {
        StandardViaduct::builder()
            .with_schema_configuration(SchemaConfiguration::from_sdl(sdl))
            .with_modules([self.resolvers()])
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
fn cortenql_over<F>(execute: impl Fn(ExecutionInput, bool) -> F + Send + Sync + 'static) -> StandardViaduct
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
    SchemaRegistry::new(configuration)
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

async fn run_for(cortenql: &StandardViaduct, id: &SchemaId, query: &str) -> JsonValue {
    cortenql.execute(ExecutionInput::new(query), id).await.unwrap().to_specification().into()
}
async fn run(cortenql: &StandardViaduct, query: &str) -> JsonValue {
    run_for(cortenql, &SchemaId::Base, query).await
}
/// The response with only the messages of the errors.
async fn messages(cortenql: &StandardViaduct, id: &SchemaId, query: &str) -> Vec<String> {
    let result = cortenql.execute(ExecutionInput::new(query), id).await.unwrap();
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
