// Ported from StandardViaductTest.kt
use std::sync::Mutex;

use cortenql_engine::api::error_builder::ErrorBuilder;
use cortenql_engine::api::error_reporter::Metadata;
use cortenql_engine::api::exceptions::GraphQLBuildError;
use cortenql_engine::api::global_id_codec::{DecodedGlobalID, GlobalIDCodec};
use cortenql_engine::api::global_id_codec_default::GlobalIDCodecDefault;
use cortenql_engine::runtime::module_loading::missing_resolver_validator::MissingResolversException;
use cortenql_engine::wiring::document_provider::NoOpPreparsedDocumentProvider;
use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_graphql::graphql_schema::SchemaProblem;
use metrics_util::debugging::DebuggingRecorder;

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
async fn resolvers_must_not_be_missing() {
    for field in ["missing: String @resolver", "missing: String @inaccessible @resolver"] {
        let sdl = format!("extend type Query {{ visible: String  {field} }}");
        let (message, cause) = build_error(build(&sdl).await);
        assert!(message.contains("Query.missing"), "{message}");
        assert!(cause.unwrap().is::<MissingResolversException>());
        let builder = CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
        assert!(builder.with_lenient_resolver_validation(true).build().await.is_ok());
    }
}

/// The codec of the service decides what an ID is, so this cannot be found when the schema is compiled.
#[tokio::test]
async fn default_values_that_are_no_global_ids_are_refused() {
    let id = |ty: &str| GlobalIDCodecDefault.serialize(ty, "1");
    let start = |argument: String, field: String| async move {
        let sdl = format!(
            r#"type Film implements Node @resolver {{ id: ID! }}  type Person implements Node @resolver {{ id: ID! }}
            input I {{ ids: [ID!] {field} }}
            extend type Query {{ film({argument}): Int @resolver }}"#
        );
        let schema = SchemaConfiguration::from_sdl(&sdl);
        CortenQL::builder().with_schema_configuration(schema).with_lenient_resolver_validation(true).build().await
    };
    let id_of = |ty: &str, default: &str| format!(r#"= {default} @idOf(type: "{ty}")"#);
    let (film, person) = (format!("{:?}", id("Film")), format!("{:?}", id("Person")));
    for (argument, field, expected) in [
        (format!("id: ID {}", id_of("Film", r#""x""#)), String::new(), r#"value "x" of 'id' in 'Query.film' at "#),
        (format!("id: ID {}", id_of("Film", &person)), String::new(), "is an ID of the type Person and not of Film"),
        ("a: Int".into(), id_of("Film", &format!("[{film}, {person}]")), "of 'ids' in 'I.ids' at "),
        (format!("i: I = {{ids: [{person}]}}"), r#"@idOf(type: "Film")"#.into(), "of 'i' in 'Query.film' at "),
    ] {
        let (message, _) = build_error(start(argument, field).await);
        assert!(message.contains(expected), "{message}");
    }
    let node = format!("id: ID {}", id_of("Node", &person));
    assert!(start(node, id_of("Film", &format!("[{film}]"))).await.is_ok());
    assert!(start(r#"id: ID = "x""#.into(), r#"@idOf(type: "Film")"#.into()).await.is_ok());
}

/// With its old name the directive hides nothing, so a schema that still has it must not start.
#[tokio::test]
async fn the_old_name_of_inaccessible_is_refused() {
    let error = build("extend type Query { visible: String  hidden: String @tenantLocal }").await.err().unwrap();
    assert!(format!("{error:?}").contains("tenantLocal"), "{error:?}");
}

#[tokio::test]
async fn builtin_resolvers_can_not_be_replaced() {
    let sdl = "type User implements Node @resolver { id: ID! }
        type Listings @namespaceType { name: String }
        extend type Query { listings: Listings }";
    for (field, builtin) in [
        ("node", "cortenql.builtin.query_node"),
        ("nodes", "cortenql.builtin.query_node"),
        ("listings", "cortenql.builtin.namespace_type"),
    ] {
        let module = Module::new("test/conflict").value(&format!("Query.{field}"), json!(null));
        let (message, cause) = build_error(module.builder(sdl).with_lenient_resolver_validation(true).build().await);
        let problem = format!("Cannot replace built-in field resolver for Query.{field}");
        for part in ["Illegal Argument found : ", &problem, "test/conflict", builtin] {
            assert!(message.contains(part), "{part} in {message}");
        }
        assert!(cause.unwrap().is::<IllegalArgumentException>());
    }
    let module = ["node", "nodes", "listings"]
        .iter()
        .fold(Module::new("test"), |module, field| module.value(&format!("Query.{field}"), json!(null)));
    let builder = module.builder(sdl).with_lenient_resolver_validation(true);
    builder.without_builtin_resolvers().build().await.unwrap();
}

/// Code generation checks these rules too, but a schema does not have to come from it.
#[tokio::test]
async fn schemas_that_break_a_rule_are_refused() {
    for (sdl, place, problem) in [
        ("extend type Query { price(copies: Int): Int }", "Query.price", "has arguments but is missing @resolver"),
        ("extend type Query { a: Int }  extend type Subscription { b: Int }", "Subscription.b", "needs @resolver"),
        (
            "type Listings @namespaceType { name: String }  extend type Query { listings: [Listings] }",
            "Query.listings",
            "@namespaceType types cannot appear in lists",
        ),
    ] {
        let error = build(sdl).await.err().unwrap_or_else(|| panic!("{sdl} is accepted"));
        assert!(error.is::<SchemaProblem>(), "{error}");
        let message = error.to_string();
        assert!(message.contains(&format!("schema.graphqls:{place}: ")) && message.contains(problem), "{message}");
    }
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
    let module = Module::new("test").value("Query.hidden", json!("value")).value("Query.visible", json!(null));
    let builder =
        module.builder("extend type Query { visible: String @resolver  hidden: String @inaccessible @resolver }");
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

/// The tests of the engine have the details of each limit. This is about the methods that set them.
#[tokio::test]
async fn the_service_sets_the_limits_of_queries() {
    let sdl = "extend type Query { a: Int  nested: Nested @resolver  echo(text: String!): String @resolver }
        type Nested { a: Int }";
    let module = Module::new("test").value("Query.a", json!(1)).value("Query.echo", json!(""));
    let module = module.value("Query.nested", json!({"a": 1}));
    let service = || module.builder(sdl);
    for (limited, allowed, refused) in [
        (service().with_max_query_fields(2), "{ a b: a }", "{ a b: a c: a }"),
        (service().with_max_query_depth(1), "{ a }", "{ nested { a } }"),
        (service().with_max_argument_bytes(100), "{ a }", &format!("{{ echo(text: {:?}) }}", "x".repeat(200))),
        (service().with_introspection(false), "{ __typename }", "{ __schema { types { name } } }"),
    ] {
        let limited = limited.build().await.unwrap();
        assert!(run(&limited, allowed).await.get("errors").is_none(), "{allowed}");
        let result = run(&limited, refused).await;
        assert!(result.get("errors").is_some() && result.get("data").is_none(), "{result}");
        let by_default = run(&service().build().await.unwrap(), refused).await;
        assert!(by_default.get("errors").is_none(), "{by_default}");
    }
}

#[tokio::test]
async fn queries_do_not_need_a_cache() {
    let builder = Module::new("test").value("Query.a", json!(1)).builder("extend type Query { a: Int }");
    let cortenql = builder.with_query_cache_bytes(0).build().await.unwrap();
    for _ in 0..2 {
        assert_eq!(data(json!({"a": 1})), run(&cortenql, "{ a }").await);
    }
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

/// The client used to get no response at all, also if a mutation of the same request had already run.
#[tokio::test]
async fn a_panic_while_an_error_is_handled_only_concerns_its_field() {
    let reporter = |_: &Throwable, _: &str, _: &Metadata| panic!("secret of the reporter");
    let builder = |_: &Throwable, _: &Metadata| -> Option<Vec<_>> { panic!("secret of the builder") };
    let service = || {
        let module = Module::new("test").field("Query.good", |_, _| async { Ok(json!("fine").into()) });
        let module = module.field("Query.bad", |_, _| async { Err(failure("no luck")) });
        module.builder("extend type Query { good: String @resolver bad: String @resolver }")
    };
    for (service, expected) in [
        (service().with_resolver_error_reporter(Arc::new(reporter)), "no luck"),
        (service().with_resolver_error_builder(Arc::new(builder)), "The error builder panicked"),
    ] {
        let result = run(&service.build().await.unwrap(), "{ good bad }").await;
        assert_eq!(json!({"good": "fine", "bad": null}), result["data"]);
        let [error] = &result["errors"].as_array().unwrap()[..] else { panic!("{result}") };
        assert_eq!(json!(["bad"]), error["path"]);
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(expected) && !message.contains("secret"), "{message}");
    }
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

#[tokio::test]
async fn the_service_decides_what_a_global_id_looks_like() {
    struct Plain;
    impl GlobalIDCodec for Plain {
        fn serialize(&self, type_name: &str, local_id: &str) -> String {
            format!("{type_name}-{local_id}")
        }
        fn deserialize(&self, _: &str) -> Outcome<DecodedGlobalID> {
            unimplemented!()
        }
    }
    let module = Module::new("test").field("Query.field", |_, context| async move {
        Ok(json!(context.global_id_codec().serialize("Film", "1")).into())
    });
    let cortenql = module.builder(FIELD).with_global_id_codec(Arc::new(Plain)).build().await.unwrap();
    assert_eq!(data(json!({"field": "Film-1"})), run(&cortenql, QUERY).await);
}

#[tokio::test]
async fn the_meter_registry_gets_the_metrics() {
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    let module = Module::new("test").value("Query.field", json!("value"));
    let cortenql = module.builder(FIELD).with_meter_registry(Arc::new(recorder)).build().await.unwrap();
    run(&cortenql, QUERY).await;
    let metrics = snapshotter.snapshot().into_vec();
    let names: Vec<_> = metrics.iter().map(|(key, ..)| key.key().name()).collect();
    for name in ["cortenql.execution", "cortenql.operation", "cortenql.field"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
}

/// A resolver that forgets a field is a mistake in the service. By default the client cannot tell it from null.
#[tokio::test]
async fn missing_fields_are_errors_if_the_service_wants_that() {
    let module = Module::new("test").value("Query.film", json!({"title": "Tides"}));
    let sdl = "extend type Query { film: Film @resolver }  type Film { title: String  year: Int }";
    for is_enabled in [false, true] {
        let cortenql = module.builder(sdl).with_missing_field_errors(is_enabled).build().await.unwrap();
        let result = run(&cortenql, "{ film { title year } }").await;
        assert_eq!(json!({"film": {"title": "Tides", "year": null}}), result["data"]);
        let paths: Vec<_> = result["errors"].as_array().into_iter().flatten().map(|error| &error["path"]).collect();
        assert_eq!(is_enabled, paths == [&json!(["film", "year"])], "{result}");
    }
}

#[tokio::test]
async fn a_request_that_takes_too_long_is_stopped() {
    let module = Module::new("test").field("Query.field", |_, _| std::future::pending());
    let builder = module.builder(FIELD).with_request_timeout(std::time::Duration::from_millis(50));
    let response = run(&builder.build().await.unwrap(), QUERY).await;
    assert_eq!(json!(null), response["data"]);
    assert_eq!("The request took too long.", response["errors"][0]["message"]);
}
