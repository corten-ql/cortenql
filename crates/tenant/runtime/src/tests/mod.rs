mod batching_test;
mod connection_test;
mod contracts_test;
mod field_batch_resolver_test;
mod field_resolver_test;
mod module_test;
mod node_resolver_test;
mod observability_test;
mod registration_test;
mod requirements_test;
mod subquery_test;

use std::future::Future;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::builder::Builder;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::resolver::*;
use vd_tenant_api::resolver_context::{FieldContext, NodeContext};
use vd_tenant_api::{Result, Throwable};

use crate::tenant_module::{load_modules, TenantModule};

/// The type of `Film.notes`.
#[derive(Debug, Clone, PartialEq)]
pub struct Notes(pub Vec<String>);

/// Generated from `starwars.graphqls`.
#[allow(dead_code)]
pub mod starwars {
    include!("../../../codegen/testdata/starwars.rs");
}
/// Generated from `contracts.graphqls`.
#[allow(dead_code)]
pub mod contracts {
    include!("../../../codegen/testdata/contracts.rs");
}
const STARWARS: &str = include_str!("../../../codegen/testdata/starwars.graphqls");

#[derive(Debug, Clone, PartialEq)]
struct TestError(&'static str);
impl std::fmt::Display for TestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for TestError {}
fn failure(message: &'static str) -> Throwable {
    Throwable::from_error(TestError(message))
}

/// Resolvers made from functions.
struct FieldFn<F: ResolverField, R> {
    requires: Box<dyn Fn() -> Requirements<F::Arguments> + Send + Sync>,
    resolve: R,
}
impl<F: UnbatchedField, R, O> FieldResolver<F> for FieldFn<F, R>
where
    R: Fn(FieldContext<F>) -> O + Send + Sync + 'static,
    O: Future<Output = Result<F::Value>> + Send,
{
    fn requires(&self) -> Requirements<F::Arguments> {
        (self.requires)()
    }
    async fn resolve(&self, ctx: FieldContext<F>) -> Result<F::Value> {
        (self.resolve)(ctx).await
    }
}
impl<F: BatchedField, R, O> BatchFieldResolver<F> for FieldFn<F, R>
where
    R: Fn(Vec<FieldContext<F>>) -> O + Send + Sync + 'static,
    O: Future<Output = Result<Vec<Result<F::Value>>>> + Send,
{
    fn requires(&self) -> Requirements<F::Arguments> {
        (self.requires)()
    }
    async fn batch_resolve(&self, contexts: Vec<FieldContext<F>>) -> Result<Vec<Result<F::Value>>> {
        (self.resolve)(contexts).await
    }
}
struct NodeFn<T, R>(R, PhantomData<fn() -> T>);
impl<T: UnbatchedNode, R, O> NodeResolver<T> for NodeFn<T, R>
where
    R: Fn(NodeContext<T>) -> O + Send + Sync + 'static,
    O: Future<Output = Result<T>> + Send,
{
    async fn resolve(&self, ctx: NodeContext<T>) -> Result<T> {
        (self.0)(ctx).await
    }
}
impl<T: BatchedNode, R, O> BatchNodeResolver<T> for NodeFn<T, R>
where
    R: Fn(Vec<NodeContext<T>>) -> O + Send + Sync + 'static,
    O: Future<Output = Result<NodeResults<T>>> + Send,
{
    async fn batch_resolve(&self, contexts: Vec<NodeContext<T>>) -> Result<NodeResults<T>> {
        (self.0)(contexts).await
    }
}

trait ModuleFns: Sized {
    fn field<F: UnbatchedField, O>(self, resolve: impl Fn(FieldContext<F>) -> O + Send + Sync + 'static) -> Self
    where
        O: Future<Output = Result<F::Value>> + Send + 'static,
    {
        self.field_with(Requirements::default, resolve)
    }
    fn field_with<F: UnbatchedField, O>(
        self,
        requires: impl Fn() -> Requirements<F::Arguments> + Send + Sync + 'static,
        resolve: impl Fn(FieldContext<F>) -> O + Send + Sync + 'static,
    ) -> Self
    where
        O: Future<Output = Result<F::Value>> + Send + 'static;
    fn batch_field<F: BatchedField, O>(
        self,
        requires: impl Fn() -> Requirements<F::Arguments> + Send + Sync + 'static,
        resolve: impl Fn(Vec<FieldContext<F>>) -> O + Send + Sync + 'static,
    ) -> Self
    where
        O: Future<Output = Result<Vec<Result<F::Value>>>> + Send + 'static;
    fn node<T: UnbatchedNode, O>(self, resolve: impl Fn(NodeContext<T>) -> O + Send + Sync + 'static) -> Self
    where
        O: Future<Output = Result<T>> + Send + 'static;
    fn batch_node<T: BatchedNode, O>(
        self,
        resolve: impl Fn(Vec<NodeContext<T>>) -> O + Send + Sync + 'static,
    ) -> Self
    where
        O: Future<Output = Result<NodeResults<T>>> + Send + 'static;
}
impl ModuleFns for TenantModule {
    fn field_with<F: UnbatchedField, O>(
        self,
        requires: impl Fn() -> Requirements<F::Arguments> + Send + Sync + 'static,
        resolve: impl Fn(FieldContext<F>) -> O + Send + Sync + 'static,
    ) -> Self
    where
        O: Future<Output = Result<F::Value>> + Send + 'static,
    {
        self.with_field::<F, _>(FieldFn { requires: Box::new(requires), resolve })
    }
    fn batch_field<F: BatchedField, O>(
        self,
        requires: impl Fn() -> Requirements<F::Arguments> + Send + Sync + 'static,
        resolve: impl Fn(Vec<FieldContext<F>>) -> O + Send + Sync + 'static,
    ) -> Self
    where
        O: Future<Output = Result<Vec<Result<F::Value>>>> + Send + 'static,
    {
        self.with_batch_field::<F, _>(FieldFn { requires: Box::new(requires), resolve })
    }
    fn node<T: UnbatchedNode, O>(self, resolve: impl Fn(NodeContext<T>) -> O + Send + Sync + 'static) -> Self
    where
        O: Future<Output = Result<T>> + Send + 'static,
    {
        self.with_node::<T, _>(NodeFn(resolve, PhantomData))
    }
    fn batch_node<T: BatchedNode, O>(self, resolve: impl Fn(Vec<NodeContext<T>>) -> O + Send + Sync + 'static) -> Self
    where
        O: Future<Output = Result<NodeResults<T>>> + Send + 'static,
    {
        self.with_batch_node::<T, _>(NodeFn(resolve, PhantomData))
    }
}

fn module() -> TenantModule {
    TenantModule::new("test")
}
async fn service(modules: impl IntoIterator<Item = TenantModule>) -> Result<StandardViaduct> {
    builder(modules)?.build().await.map_err(Into::into)
}
fn builder(modules: impl IntoIterator<Item = TenantModule>) -> Result<Builder> {
    builder_for(STARWARS, modules)
}
fn builder_for(sdl: &str, modules: impl IntoIterator<Item = TenantModule>) -> Result<Builder> {
    let (sources, code) = load_modules(modules)?;
    let builder = StandardViaduct::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
    // Each test only has the resolvers that it needs.
    Ok(builder.with_code(code).with_module_config_sources(sources).with_lenient_resolver_validation(true))
}

#[derive(Debug, PartialEq)]
struct Response {
    data: JsonValue,
    /// Each with its path, as in `film.title: message`.
    errors: Vec<String>,
}
impl Response {
    /// For requests without errors.
    fn into_data(self) -> JsonValue {
        assert!(self.errors.is_empty(), "{:?}", self.errors);
        self.data
    }
}
async fn execute(modules: impl IntoIterator<Item = TenantModule>, input: ExecutionInput) -> Response {
    run_with(STARWARS, modules, input).await
}
async fn run_with(sdl: &str, modules: impl IntoIterator<Item = TenantModule>, input: ExecutionInput) -> Response {
    let service = builder_for(sdl, modules).unwrap().build().await.unwrap_or_else(|error| panic!("{error}"));
    let result = service.execute(input, &SchemaId::Base).await.unwrap().to_specification();
    let error = |error: &JsonValue| {
        let path = error["path"].as_array().into_iter().flatten();
        let path: Vec<_> = path.map(|it| it.as_str().map_or_else(|| it.to_string(), str::to_owned)).collect();
        format!("{}: {}", path.join("."), error["message"].as_str().unwrap())
    };
    let errors = result.get("errors").and_then(JsonValue::as_array).into_iter().flatten().map(error).collect();
    Response { data: result.get("data").cloned().unwrap_or_default(), errors }
}
async fn run(module: TenantModule, query: &str) -> Response {
    execute([module], ExecutionInput::new(query)).await
}
/// For requests without errors.
async fn data(module: TenantModule, query: &str) -> JsonValue {
    run(module, query).await.into_data()
}

/// The error and its causes.
fn causes(error: Throwable) -> String {
    let chain = std::iter::successors(Some(error), |error| error.throwable_cause().cloned());
    chain.map(|error| error.to_string()).collect::<Vec<_>>().join("\n")
}

fn global_id(type_name: &str, id: &str) -> String {
    GlobalIDCodecDefault.serialize(type_name, id)
}

/// What resolvers have seen, in order.
#[derive(Clone)]
struct Log<T>(Arc<Mutex<Vec<T>>>);
impl<T> Default for Log<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}
impl<T> Log<T> {
    fn add(&self, item: T) {
        self.0.lock().unwrap().push(item);
    }
    fn take(&self) -> Vec<T> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}
