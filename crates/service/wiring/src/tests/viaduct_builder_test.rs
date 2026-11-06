// Ported from ViaductBuilderTest.kt and BasicViaductFactoryTest.kt, with the resources of their module.
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Map, Value as JsonValue};
use vd_engine_api::checker_executor::NoOpCheckerExecutorFactory;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::GraphQLBuildError;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::proxy_resolver_factory::NoOpProxyResolverFactory;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_service_api::error_reporter::NoopErrorReporter;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_service_api::resolver_error_builder::NoopResolverErrorBuilder;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_shared_bootstrap::execution_registry::{
    ExecutionRegistryConfigFile, FieldEntryConfig, InjectionStrategy, NodeEntryConfig,
};
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::class_loader::{ClassLoader, EmbeddedClassLoader};

use crate::basic_viaduct_factory::{create, create_with};
use crate::schema_scope_info::SchemaScopeInfo;
use crate::viaduct_builder::ViaductBuilder;

const MODULE: &str = "META-INF/viaduct/execution-manifest/module/service-wiring-test/generated/\
                      com.airbnb.viaduct.module-gradle-plugin/service-wiring-test.json";
const SCHEMA: &str = "META-INF/viaduct/final-schema/application/source/test_schema.graphqls";
const SDL: &str = r#"
    extend type Query @scope(to: ["viaduct-public"]) { greeting: String @resolver }
    extend type Query @scope(to: ["testA"]) { fieldA: String  tenantLocalField: String @tenantLocal }
    extend type Query @scope(to: ["testB"]) { fieldB: String }
    extend type Query @scope(to: ["publicScope"]) { helloWorld: String @resolver }"#;

struct TestExecutors;
impl ExecutorFactory for TestExecutors {
    fn create_field_resolver_executor(
        &self,
        config_data: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        let id = format!("{}.{}", config_data.type_name, config_data.field_name);
        Ok(Arc::new(TestResolver { id, metadata: ResolverMetadata::for_mock("test-resolver") }))
    }
    fn create_node_resolver_executor(
        &self,
        _: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        unreachable!("there are only resolvers for fields")
    }
}
struct TestResolver {
    id: String,
    metadata: ResolverMetadata,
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
        false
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
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        let value = if self.id == "Query.greeting" { json!("Hello from the resolver") } else { json!(null) };
        async move { Ok(selectors.iter().map(|it| (it.clone(), Ok(value.clone().into()))).collect()) }.boxed()
    }
}

fn resources() -> Arc<dyn ClassLoader> {
    let field = |name: &str| FieldEntryConfig {
        type_name: "Query".into(),
        field_name: name.into(),
        is_batching: false,
        is_selective: false,
        attribution: "service-wiring-test".into(),
        object_selections: None,
        query_selections: None,
        tenant_api_data: Map::new(),
    };
    let config = ExecutionRegistryConfigFile {
        tenant_name: Some("service-wiring-test".into()),
        api_name: Some("test".into()),
        fields: ["helloWorld", "fieldA", "fieldB", "tenantLocalField", "greeting"].map(field).into(),
        injection_strategy: InjectionStrategy::SE_DEFINED,
        ..ExecutionRegistryConfigFile::new("example.TestExecutors")
    };
    let mut resources = EmbeddedClassLoader::new();
    resources.add(ViaductResourceIndexes::EXECUTION_REGISTRY, MODULE.as_bytes());
    resources.add(MODULE, config.to_json().as_bytes());
    resources.add(ViaductResourceIndexes::SCHEMA, SCHEMA.as_bytes());
    resources.add(SCHEMA, SDL.as_bytes());
    Arc::new(resources)
}
fn code() -> CodeRegistry {
    CodeRegistry::default()
        .with_executor_factory("example.TestExecutors", |_, _| Ok(Arc::new(TestExecutors) as Arc<dyn ExecutorFactory>))
}
fn public() -> SchemaScopeInfo {
    SchemaScopeInfo::scoped("public", ["publicScope"]).unwrap()
}
async fn run(viaduct: &StandardViaduct, id: &SchemaId, query: &str) -> JsonValue {
    viaduct.execute(ExecutionInput::new(query), id).await.unwrap().to_specification().into()
}

#[tokio::test]
async fn a_service_with_default_settings() {
    let viaduct = create(resources(), code()).await.unwrap();
    let expected = json!({"data": {"__typename": "Query", "greeting": "Hello from the resolver"}});
    assert_eq!(expected, run(&viaduct, &SchemaId::Base, "{ __typename greeting }").await);
    // The base schema has all scopes, but no tenant-local fields.
    let expected = json!({"data": {"fieldA": null, "fieldB": null}});
    assert_eq!(expected, run(&viaduct, &SchemaId::Base, "{ fieldA fieldB }").await);
    let result = run(&viaduct, &SchemaId::Base, "{ tenantLocalField }").await;
    assert_eq!(json!(null), result["data"]);
    let message = result["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains("Field 'tenantLocalField' in type 'Query' is undefined"), "{message}");
}

#[tokio::test]
async fn a_service_with_chosen_schemas() {
    let create = |schemas: Vec<SchemaScopeInfo>| {
        create_with(resources(), code(), Arc::new(SharedTenantModuleInjectorFactory::naive()), schemas)
    };
    let viaduct = create(vec![public()]).await.unwrap();
    let expected = json!({"data": {"helloWorld": null}});
    assert_eq!(expected, run(&viaduct, &public().schema_id(), "{ helloWorld }").await);
    let result = run(&viaduct, &SchemaId::Base, "{ helloWorld }").await;
    assert!(result["errors"][0]["message"].as_str().unwrap().starts_with("Schema not found"), "{result}");

    let unknown = SchemaScopeInfo::scoped("scoped", ["unknown"]).unwrap();
    assert!(create(vec![SchemaScopeInfo::BASE, unknown]).await.is_err());
    let error = create(vec![]).await.err().unwrap();
    assert!(error.is::<IllegalArgumentException>());
    assert!(error.to_string().contains("SchemaScopeInfo::BASE"), "{error}");
}

#[tokio::test]
async fn resolvers_are_missing_without_an_injector_factory() {
    let builder = ViaductBuilder::new(resources(), code()).with_scoped_schemas([public()]).unwrap();
    let error = builder.clone().build().await.err().unwrap();
    assert!(error.is::<GraphQLBuildError>());
    assert!(error.to_string().contains("helloWorld"), "{error}");
    assert!(builder.with_lenient_resolver_validation(true).build().await.is_ok());
}

#[tokio::test]
async fn all_settings_together() {
    let builder = ViaductBuilder::new(resources(), code())
        .with_tenant_module_injector_factory(Arc::new(SharedTenantModuleInjectorFactory::naive()))
        .with_resolver_error_reporter(Arc::new(NoopErrorReporter))
        .with_resolver_error_builder(Arc::new(NoopResolverErrorBuilder))
        .with_global_id_codec(Arc::new(GlobalIDCodecDefault))
        .with_checker_executor_factory_creator(|_| Ok(Arc::new(NoOpCheckerExecutorFactory)))
        .with_proxy_resolver_factory(Arc::new(NoOpProxyResolverFactory));
    let viaduct = builder.build().await.unwrap();
    let expected = json!({"data": {"greeting": "Hello from the resolver"}});
    assert_eq!(expected, run(&viaduct, &SchemaId::Base, "{ greeting }").await);
}
