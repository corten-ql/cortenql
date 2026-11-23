// Ported from StandardViaductTest.kt
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use futures_util::future::ready;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::exceptions::GraphQLBuildError;
use vd_engine_api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use vd_engine_api::resolved_engine_object_data::EngineObjectDataBuilder;
use vd_engine_runtime::mat::MatSettings;
use vd_engine_runtime::resolver_data_fetcher::NoTenantNames;
use vd_engine_runtime::tenant_loading::missing_resolver_validator::MissingResolversException;
use vd_engine_wiring::document_provider::NoOpPreparsedDocumentProvider;
use vd_service_api::code_injector::{Class, CodeInjector};
use vd_service_api::error_builder::ErrorBuilder;
use vd_service_api::error_reporter::Metadata;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::IllegalArgumentException;

use super::*;
use crate::engine_registry::INTERNAL_FULL_SCHEMA;

const FIELD: &str = "extend type Query { field: String @resolver }";
const QUERY: &str = "{ field }";

async fn build(sdl: &str) -> Outcome<StandardViaduct> {
    StandardViaduct::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl)).build().await
}
/// The message of the build error, and its cause.
#[track_caller]
fn build_error(result: Outcome<StandardViaduct>) -> (String, Option<Throwable>) {
    let error = result.err().expect("the service is invalid");
    let error = error.downcast_ref::<GraphQLBuildError>().unwrap_or_else(|| panic!("{error}"));
    (error.message.clone(), error.cause.clone())
}

#[tokio::test]
async fn subscriptions_are_not_supported() {
    let sdl = "extend type Query { user: String }  extend type Subscription { updated: String }";
    let expected = "Viaduct does not currently support subscriptions.";
    for configuration in [SchemaConfiguration::from_sdl(sdl), SchemaConfiguration::from_sdl(sdl).with_scopes([])] {
        let builder = StandardViaduct::builder().with_schema_configuration(configuration);
        assert_eq!(expected, build_error(builder.clone().build().await).0);
        assert!(builder.clone().allow_subscriptions(true).build().await.is_ok());
        assert!(builder.enable_airbnb_bypass_do_not_use(Arc::new(NoTenantNames)).build().await.is_ok());
    }
    assert!(build("extend type Query { a: String }  extend type Mutation { b: String }").await.is_ok());

    // Clients do not see this one.
    let sdl = "extend type Query { user: String }  extend type Subscription { internal: String @tenantLocal }";
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes([]);
    let viaduct = StandardViaduct::builder().with_schema_configuration(configuration).build().await.unwrap();
    assert_eq!(0, viaduct.engine_registry().schemas().schema_ids().count());
    let errors = messages(&viaduct, &SchemaId::Base, "{ user }").await;
    assert_eq!(["Schema not found for schemaId=SchemaId(id='BASE')"], errors[..]);
}

#[tokio::test]
async fn resolvers_must_not_be_missing() {
    for field in ["missing: String @resolver", "missing: String @tenantLocal @resolver"] {
        let sdl = format!("extend type Query {{ visible: String  {field} }}");
        let (message, cause) = build_error(build(&sdl).await);
        assert!(message.contains("Query.missing"), "{message}");
        assert!(cause.unwrap().is::<MissingResolversException>());
        let builder = StandardViaduct::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
        assert!(builder.with_lenient_resolver_validation(true).build().await.is_ok());
    }
}

#[tokio::test]
async fn builtin_resolvers_can_not_be_replaced() {
    let sdl = "type User implements Node { id: ID! }
        type Listings @namespaceType { name: String }
        extend type Query { listings: Listings }";
    for (field, api) in
        [("node", "builtin_query_node"), ("nodes", "builtin_query_node"), ("listings", "builtin_namespace_type")]
    {
        let module = Module::new("test/conflict").value(&format!("Query.{field}"), json!(null));
        let (message, cause) = build_error(module.builder(sdl).build().await);
        let problem = format!("Cannot replace built-in field resolver for Query.{field}");
        for part in ["Illegal Argument found : ", &problem, "test/conflict", api] {
            assert!(message.contains(part), "{part} in {message}");
        }
        assert!(cause.unwrap().is::<IllegalArgumentException>());
    }
    let module = ["node", "nodes", "listings"].iter().fold(Module::new("test"), |module, field| {
        module.value(&format!("Query.{field}"), json!(null))
    });
    module.builder(sdl).without_builtin_resolvers().build().await.unwrap();
    let wrapped = "type Listings @namespaceType { name: String }  extend type Query { listings: [Listings] }";
    let (message, cause) = build_error(build(wrapped).await);
    assert!(message.starts_with("Invalid DispatcherRegistryFactory configuration."), "{message}");
    assert!(cause.unwrap().to_string().contains("wrapped namespace type"));
}

#[derive(Default)]
struct Injectors(Mutex<Vec<String>>);
impl TenantModuleInjectorFactory for Injectors {
    fn bootstrap<'a>(
        &'a self,
        tenant_name: &'a str,
        _: Option<&'a Class>,
    ) -> BoxFuture<'a, Outcome<Arc<dyn CodeInjector>>> {
        self.0.lock().unwrap().push(tenant_name.into());
        ready(Ok(<dyn CodeInjector>::naive())).boxed()
    }
    fn on_bootstrap_complete(&self) -> BoxFuture<'_, Outcome<()>> {
        self.0.lock().unwrap().push("complete".into());
        ready(Ok(())).boxed()
    }
}

#[tokio::test]
async fn the_injector_factory_is_told_when_all_tenants_have_one() {
    for (sources, expected) in [(vec![], vec!["complete"]), (vec!["test"], vec!["test", "complete"])] {
        let module = Module::new("test").value("Query.field", json!(1));
        let sources = sources.iter().map(|_| module.source(InjectionStrategy::SE_DEFINED)).collect();
        let injectors = Arc::new(Injectors::default());
        let builder = module.builder("extend type Query { field: Int }").with_module_config_sources(sources);
        builder.with_tenant_module_injector_factory(injectors.clone()).build().await.unwrap();
        assert_eq!(expected, *injectors.0.lock().unwrap());
    }
}

fn manifest(tenant: &str) -> String {
    format!(
        "META-INF/viaduct/execution-manifest/module/{tenant}/generated/com.airbnb.viaduct.module-gradle-plugin/\
         {tenant}.json"
    )
}
/// A service that finds its modules in the resources.
fn from_index(module: &Module, indexed: &[(&str, &str)]) -> Builder {
    StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(FIELD))
        .with_code(module.code())
        .with_resources(resources(ViaductResourceIndexes::EXECUTION_REGISTRY, indexed, &[]))
}

#[tokio::test]
async fn modules_are_found_in_the_resources() {
    let own = Module::new("own").value("Query.field", json!("own injector"));
    let service = Module::new("service").value("Query.field", json!("injector of the service"));
    let own_config = own.config(InjectionStrategy::NONE).to_json();
    let service_config = service.config(InjectionStrategy::SE_DEFINED).to_json();
    let paths = [manifest("own"), manifest("service")];
    let both = [(&*paths[0], &*own_config), (&*paths[1], &*service_config)];

    // Without an injector factory, the modules that need one are skipped.
    let viaduct = from_index(&own, &both).build().await.unwrap();
    assert_eq!(data(json!({"field": "own injector"})), run(&viaduct, QUERY).await);
    let injectors = Arc::new(SharedTenantModuleInjectorFactory::naive());
    let builder = from_index(&service, &both[1..]).with_tenant_module_injector_factory(injectors.clone());
    assert_eq!(data(json!({"field": "injector of the service"})), run(&builder.build().await.unwrap(), QUERY).await);

    let no_index = StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl("extend type Query { field: String }"));
    assert!(no_index.clone().build().await.is_ok());
    let error = no_index.with_tenant_module_injector_factory(injectors).build().await.err().unwrap();
    assert!(error.to_string().contains("No Viaduct execution-registry resource index found"), "{error}");
}

#[tokio::test]
async fn invalid_configs_are_named_also_if_they_would_be_skipped() {
    let module = Module::new("service").value("Query.field", json!(null));
    let path = manifest("service");
    for config in ["{", r#"{"version": "0", "executorFactory": "example.Factory"}"#] {
        let error = from_index(&module, &[(&path, config)]).build().await.err().unwrap();
        assert!(error.is::<IllegalArgumentException>() && error.to_string().contains(&path), "{error}");
    }
    let (config, copy) = (module.config(InjectionStrategy::SE_DEFINED).to_json(), manifest("copy"));
    let error = from_index(&module, &[(&path, &config), (&copy, &config)]).build().await.err().unwrap();
    for part in ["<service, kotlin>", &path, &copy] {
        assert!(error.to_string().contains(part), "{part} in {error}");
    }
}

#[tokio::test]
async fn modules_that_are_given() {
    let module = Module::new("given").value("Query.field", json!("value"));
    let builder = StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(FIELD))
        .with_code(module.code());
    let own = builder.clone().with_module_config_sources(vec![module.source(InjectionStrategy::NONE)]);
    assert_eq!(data(json!({"field": "value"})), run(&own.build().await.unwrap(), QUERY).await);
    let service = builder.with_module_config_sources(vec![module.source(InjectionStrategy::SE_DEFINED)]);
    let error = service.build().await.err().unwrap();
    assert!(error.is::<IllegalArgumentException>());
    for part in ["<given, kotlin>", "'given'", "TenantModuleInjectorFactory"] {
        assert!(error.to_string().contains(part), "{part} in {error}");
    }
}

#[tokio::test]
async fn new_code_can_reuse_the_schemas() {
    let build = |value: &str| Module::new("test").value("Query.field", json!(value)).builder(FIELD);
    let old = build("old").build().await.unwrap();
    let new = build("new").build_with_reused_schemas(&old).await.unwrap();
    let schema = |viaduct: &StandardViaduct| viaduct.schema(&SchemaId::Base).unwrap();
    assert_eq!(schema(&old), schema(&new));
    assert_eq!(data(json!({"field": "old"})), run(&old, QUERY).await);
    assert_eq!(data(json!({"field": "new"})), run(&new, QUERY).await);
    assert_ne!(schema(&old), schema(&build("other").build().await.unwrap()));
}

#[tokio::test]
async fn each_engine_has_its_own_document_provider() {
    let ids = Arc::new(Mutex::new(vec![]));
    let add = ids.clone();
    let module = Module::new("test").value("Query.hidden", json!("value"));
    let builder = module.builder("extend type Query { visible: String  hidden: String @tenantLocal @resolver }");
    let viaduct = builder.with_document_provider_factory(Arc::new(move |id, schema| {
        add.lock().unwrap().push((id.clone(), fields_of_query(schema).len()));
        Arc::new(NoOpPreparsedDocumentProvider)
    }));
    let viaduct = viaduct.build().await.unwrap();
    let errors = messages(&viaduct, &SchemaId::Base, "{ hidden }").await;
    assert!(errors[0].contains("Field 'hidden' in type 'Query' is undefined"), "{errors:?}");
    let engine = viaduct.engine_registry().full_schema_engine().unwrap();
    let result = engine.execute(ExecutionInput::new("{ hidden }"), false).await.unwrap();
    assert_eq!(data(json!({"hidden": "value"})), JsonValue::from(result.to_specification()));
    assert_eq!([(SchemaId::Base, 1), (INTERNAL_FULL_SCHEMA, 2)], ids.lock().unwrap()[..]);
}

struct AddsResponseKey;
impl MaterializedFieldValueReader for AddsResponseKey {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        async move {
            let mut read = DefaultMaterializedFieldValueReader.read(source, field_name, response_key).await?;
            if field_name == "name" {
                let value = read.value.to_json().unwrap();
                read.value = json!(format!("{}:{response_key}", value.as_str().unwrap())).into();
            }
            Ok(read)
        }
        .boxed()
    }
}

#[tokio::test]
async fn settings_for_selective_resolvers_reach_the_engine() {
    let sdl = "extend type Query { outer: Outer @resolver }
        type Outer { inner: Inner  inners: [Inner] }
        type Inner { name: String  nullableName: String }";
    let calls = Arc::new(AtomicUsize::new(0));
    let add = calls.clone();
    let module = Module::new("test").selective_field("Query.outer", move |_, context| {
        add.fetch_add(1, SeqCst);
        let builder = |name: &str| {
            EngineObjectDataBuilder::from(context.full_schema().schema().get_object(name).unwrap().clone())
        };
        let mut inner = builder("Inner");
        inner.put("name", json!("value"));
        inner.put("nullableName", json!(null));
        let inner: EngineValue = inner.build().into();
        let mut outer = builder("Outer");
        outer.put("inner", inner.clone());
        outer.put("inners", vec![inner]);
        ready(Ok(outer.build().into()))
    });
    let settings = MatSettings { is_enabled: true, ..MatSettings::default() };
    let custom = MatSettings { field_value_reader: Arc::new(AddsResponseKey), ..settings.clone() };
    for (settings, selected, other) in [(settings, "value", "value"), (custom, "value:selected", "value:other")] {
        let viaduct = module.builder(sdl).with_mat_settings(settings).build().await.unwrap();
        let query = "{ outer { inner { selected: name nullableName } inners { other: name } } }";
        let expected = json!({
            "outer": {"inner": {"selected": selected, "nullableName": null}, "inners": [{ "other": other }]},
        });
        assert_eq!(data(expected), run(&viaduct, query).await);
    }
    assert_eq!(2, calls.load(SeqCst));
}

#[tokio::test]
async fn the_error_reporter_hears_of_failed_resolvers() {
    let reports = Arc::new(Mutex::new(vec![]));
    let add = reports.clone();
    let reporter = move |error: &Throwable, _: &str, metadata: &Metadata| {
        add.lock().unwrap().push((metadata.field_name.clone(), error.to_string()));
    };
    let module = Module::new("test").field("Query.field", |_, _| async { Err(failure("broken")) });
    let viaduct = module.builder(FIELD).with_resolver_error_reporter(Arc::new(reporter)).build().await.unwrap();
    assert_eq!(json!({"field": null}), run(&viaduct, QUERY).await["data"]);
    let reports = reports.lock().unwrap();
    let [(field, error)] = &reports[..] else { panic!("{reports:?}") };
    assert_eq!(Some("field"), field.as_deref());
    assert!(error.contains("broken"), "{error}");
}

#[tokio::test]
async fn the_error_builder_decides_how_failures_look() {
    let module = Module::new("test").field("Query.field", |_, _| async { Err(failure("secret")) });
    let builder = |error: &Throwable, metadata: &Metadata| {
        let is_expected = error.to_string().contains("secret");
        is_expected.then(|| vec![ErrorBuilder::from_metadata(metadata).message("Sorry").extension("code", 7).build()])
    };
    let viaduct = module.builder(FIELD).with_resolver_error_builder(Arc::new(builder)).build().await.unwrap();
    let result = run(&viaduct, QUERY).await;
    let error = &result["errors"][0];
    assert_eq!((&json!("Sorry"), &json!(["field"])), (&error["message"], &error["path"]));
    assert_eq!(json!(7), error["extensions"]["code"]);
}
