// Ported from StandardViaductTest.kt
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::error_builder::ErrorBuilder;
use cortenql_engine::api::error_reporter::Metadata;
use cortenql_engine::api::exceptions::GraphQLBuildError;
use cortenql_engine::api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_engine::runtime::mat::MatSettings;
use cortenql_engine::runtime::module_loading::missing_resolver_validator::MissingResolversException;
use cortenql_engine::wiring::document_provider::NoOpPreparsedDocumentProvider;
use cortenql_errors::throwable::IllegalArgumentException;
use futures_util::future::ready;

use super::*;
use crate::engine_registry::INTERNAL_FULL_SCHEMA;

const FIELD: &str = "extend type Query { field: String @resolver }";
const QUERY: &str = "{ field }";

async fn build(sdl: &str) -> Outcome<CortenQL> {
    CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl)).build().await
}
/// The message of the build error, and its cause.
#[track_caller]
fn build_error(result: Outcome<CortenQL>) -> (String, Option<Throwable>) {
    let error = result.err().expect("the service is invalid");
    let error = error.downcast_ref::<GraphQLBuildError>().unwrap_or_else(|| panic!("{error}"));
    (error.message.clone(), error.cause.clone())
}

#[tokio::test]
async fn subscriptions_are_not_supported() {
    let sdl = "extend type Query { user: String }  extend type Subscription { updated: String }";
    let expected = "CortenQL does not currently support subscriptions.";
    for configuration in [SchemaConfiguration::from_sdl(sdl), SchemaConfiguration::from_sdl(sdl).with_scopes([])] {
        let builder = CortenQL::builder().with_schema_configuration(configuration);
        assert_eq!(expected, build_error(builder.clone().build().await).0);
        assert!(builder.allow_subscriptions(true).build().await.is_ok());
    }
    assert!(build("extend type Query { a: String }  extend type Mutation { b: String }").await.is_ok());

    // Clients do not see this one.
    let sdl = "extend type Query { user: String }  extend type Subscription { internal: String @tenantLocal }";
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes([]);
    let cortenql = CortenQL::builder().with_schema_configuration(configuration).build().await.unwrap();
    assert_eq!(0, cortenql.engine_registry().schemas().schema_ids().count());
    let errors = messages(&cortenql, &SchemaId::Base, "{ user }").await;
    assert_eq!(["Schema not found for schemaId=SchemaId(id='BASE')"], errors[..]);
}

#[tokio::test]
async fn resolvers_must_not_be_missing() {
    for field in ["missing: String @resolver", "missing: String @tenantLocal @resolver"] {
        let sdl = format!("extend type Query {{ visible: String  {field} }}");
        let (message, cause) = build_error(build(&sdl).await);
        assert!(message.contains("Query.missing"), "{message}");
        assert!(cause.unwrap().is::<MissingResolversException>());
        let builder = CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
        assert!(builder.with_lenient_resolver_validation(true).build().await.is_ok());
    }
}

#[tokio::test]
async fn builtin_resolvers_can_not_be_replaced() {
    let sdl = "type User implements Node { id: ID! }
        type Listings @namespaceType { name: String }
        extend type Query { listings: Listings }";
    for (field, builtin) in [
        ("node", "cortenql.builtin.query_node"),
        ("nodes", "cortenql.builtin.query_node"),
        ("listings", "cortenql.builtin.namespace_type"),
    ] {
        let module = Module::new("test/conflict").value(&format!("Query.{field}"), json!(null));
        let (message, cause) = build_error(module.builder(sdl).build().await);
        let problem = format!("Cannot replace built-in field resolver for Query.{field}");
        for part in ["Illegal Argument found : ", &problem, "test/conflict", builtin] {
            assert!(message.contains(part), "{part} in {message}");
        }
        assert!(cause.unwrap().is::<IllegalArgumentException>());
    }
    let module = ["node", "nodes", "listings"]
        .iter()
        .fold(Module::new("test"), |module, field| module.value(&format!("Query.{field}"), json!(null)));
    module.builder(sdl).without_builtin_resolvers().build().await.unwrap();
    let wrapped = "type Listings @namespaceType { name: String }  extend type Query { listings: [Listings] }";
    let (message, cause) = build_error(build(wrapped).await);
    assert!(message.starts_with("Invalid DispatcherRegistryFactory configuration."), "{message}");
    assert!(cause.unwrap().to_string().contains("wrapped namespace type"));
}

#[tokio::test]
async fn modules_that_are_given() {
    let first = Module::new("first").value("Query.field", json!("value"));
    let second = Module::new("second").value("Query.other", json!(1));
    let builder = CortenQL::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(format!("{FIELD} extend type Query {{ other: Int }}")))
        .with_modules([first.resolvers()])
        .with_modules([second.resolvers()]);
    let result = run(&builder.build().await.unwrap(), "{ field other }").await;
    assert_eq!(data(json!({"field": "value", "other": 1})), result);
}

#[tokio::test]
async fn a_service_needs_a_schema() {
    let error = CortenQL::builder().build().await.err().unwrap();
    assert!(error.is::<IllegalArgumentException>());
    assert!(error.to_string().contains("with_schema_configuration"), "{error}");
}

#[tokio::test]
async fn new_code_can_reuse_the_schemas() {
    let build = |value: &str| Module::new("test").value("Query.field", json!(value)).builder(FIELD);
    let old = build("old").build().await.unwrap();
    let new = build("new").build_with_reused_schemas(&old).await.unwrap();
    let schema = |cortenql: &CortenQL| cortenql.schema(&SchemaId::Base).unwrap();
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
    let cortenql = builder.with_document_provider_factory(Arc::new(move |id, schema| {
        add.lock().unwrap().push((id.clone(), fields_of_query(schema).len()));
        Arc::new(NoOpPreparsedDocumentProvider)
    }));
    let cortenql = cortenql.build().await.unwrap();
    let errors = messages(&cortenql, &SchemaId::Base, "{ hidden }").await;
    assert!(errors[0].contains("Field 'hidden' in type 'Query' is undefined"), "{errors:?}");
    let engine = cortenql.engine_registry().full_schema_engine().unwrap();
    let result = engine.execute(ExecutionInput::new("{ hidden }"), false).await.unwrap();
    assert_eq!(data(json!({"hidden": "value"})), JsonValue::from(result.to_specification()));
    assert_eq!([(SchemaId::Base, 1), (INTERNAL_FULL_SCHEMA, 2)], ids.lock().unwrap()[..]);
}

#[tokio::test]
async fn queries_do_not_need_a_cache() {
    let builder = Module::new("test").value("Query.a", json!(1)).builder("extend type Query { a: Int }");
    let cortenql = builder.with_query_cache_bytes(0).build().await.unwrap();
    for _ in 0..2 {
        assert_eq!(data(json!({"a": 1})), run(&cortenql, "{ a }").await);
    }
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
        let cortenql = module.builder(sdl).with_mat_settings(settings).build().await.unwrap();
        let query = "{ outer { inner { selected: name nullableName } inners { other: name } } }";
        let expected = json!({
            "outer": {"inner": {"selected": selected, "nullableName": null}, "inners": [{ "other": other }]},
        });
        assert_eq!(data(expected), run(&cortenql, query).await);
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
    let cortenql = module.builder(FIELD).with_resolver_error_reporter(Arc::new(reporter)).build().await.unwrap();
    assert_eq!(json!({"field": null}), run(&cortenql, QUERY).await["data"]);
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
    let cortenql = module.builder(FIELD).with_resolver_error_builder(Arc::new(builder)).build().await.unwrap();
    let result = run(&cortenql, QUERY).await;
    let error = &result["errors"][0];
    assert_eq!((&json!("Sorry"), &json!(["field"])), (&error["message"], &error["path"]));
    assert_eq!(json!(7), error["extensions"]["code"]);
}
