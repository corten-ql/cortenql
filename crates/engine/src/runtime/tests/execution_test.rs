//! What graphql-java does upstream, and resolvers from end to end.
use std::future::ready;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, denied, error, errors, Setup, TestChecker, TestNodeResolver, TestResolver};
use super::{object_type, plain_schema};
use crate::api::checker_result::CheckerResult;
use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::{ErrorReporter, Metadata};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::from_selection_set_variables;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation};
use crate::runtime::resolvers::data_fetcher::DataFetcherResult;
use crate::runtime::value::Outcome;

#[tokio::test]
async fn finds_the_operation() {
    let mut setup = Setup::new("type Query { a: Int b: Int }");
    setup.root = json!({"a": 1, "b": 2});
    assert_eq!(json!({"a": 1}), setup.data("query A { a }").await);
    let both = "query A { a } query B { b }";
    let result = setup.run(both).await;
    assert_eq!(None, result.data);
    assert_eq!(vec![": Must provide operation name if query contains multiple operations."], errors(&result));
    assert_eq!(None, result.to_specification()["errors"][0].get("locations"));
    setup.operation_name = Some("B".into());
    assert_eq!(json!({"b": 2}), setup.data(both).await);
    setup.operation_name = Some("C".into());
    assert_eq!(vec![": Unknown operation named 'C'."], errors(&setup.run(both).await));
    setup.operation_name = Some(String::new());
    assert_eq!(json!({"a": 1}), setup.data("query A { a }").await);
}

#[tokio::test]
async fn variables_are_coerced() {
    let mut setup = Setup::new("type Query { echo(value: Int): Int }").fetch("Query.echo", |environment| {
        super::execution_test_helpers::value(environment.arguments()["value"].clone())
    });
    let query = "query ($v: Int! = 5) { echo(value: $v) }";
    assert_eq!(json!({"echo": 5}), setup.data(query).await);
    setup.variables = json!({"v": 7});
    assert_eq!(json!({"echo": 7}), setup.data(query).await);
    // Numbers were strings once.
    setup.variables = json!({"v": "7"});
    assert_eq!(json!({"echo": 7}), setup.data(query).await);
    setup.variables = json!({"v": {}});
    let result = setup.run(query).await;
    assert_eq!(None, result.data);
    assert_eq!(1, result.errors.len());
    assert!(result.errors[0].message.contains("'v'"), "{:?}", result.errors);
    assert_eq!((1, 8), {
        let location = &result.errors[0].locations.as_ref().unwrap()[0];
        (location.line, location.column)
    });
}

const INTROSPECTED: &str = r#"
    "A query" type Query {
        "A field" foo(a: Int = 3, old: Int @deprecated): [Foo!]!
        old: Int @deprecated(reason: "why")
    }
    interface Named { name: String }
    type Foo implements Named { name: String }
    type Bar implements Named { name: String }
    union Both = Foo | Bar
    enum Color { RED GREEN @deprecated }
    input In { x: Int! = 1 y: [String] }
    input One @oneOf { a: Int b: Int }
    scalar Url @specifiedBy(url: "https://example.com")
"#;

#[tokio::test]
async fn introspection_describes_types() {
    let setup = Setup::new(INTROSPECTED);
    let query = r#"{
        __schema { queryType { name } mutationType { name } types { name } directives { name isRepeatable locations } }
        query: __type(name: "Query") {
            kind name description
            fields {
                name description
                type { kind name ofType { kind ofType { kind ofType { kind name } } } }
                args { name type { name } defaultValue }
            }
            all: fields(includeDeprecated: true) {
                name isDeprecated deprecationReason args(includeDeprecated: true) { name }
            }
            enumValues { name }
        }
        named: __type(name: "Named") { kind possibleTypes { name } fields { name } }
        both: __type(name: "Both") { kind possibleTypes { name } fields { name } }
        foo: __type(name: "Foo") { interfaces { name } possibleTypes { name } __typename }
        color: __type(name: "Color") {
            kind enumValues { name } all: enumValues(includeDeprecated: true) { name deprecationReason }
        }
        oneOf: __type(name: "One") { isOneOf }
        input: __type(name: "In") { kind isOneOf inputFields { name defaultValue type { kind ofType { name } } } }
        url: __type(name: "Url") { kind specifiedByURL isOneOf }
        missing: __type(name: "Missing") { name }
        __typename
    }"#;
    let data = setup.data(query).await;
    assert_eq!(json!({"name": "Query"}), data["__schema"]["queryType"]);
    assert!(data["__schema"]["types"].as_array().unwrap().contains(&json!({"name": "Both"})));
    let include = json!({
        "name": "include",
        "isRepeatable": false,
        "locations": ["FIELD", "FRAGMENT_SPREAD", "INLINE_FRAGMENT"],
    });
    assert!(data["__schema"]["directives"].as_array().unwrap().contains(&include));

    let query = &data["query"];
    assert_eq!((json!("OBJECT"), json!("A query"), json!(null)), {
        (query["kind"].clone(), query["description"].clone(), query["enumValues"].clone())
    });
    let foo = json!({
        "name": "foo",
        "description": "A field",
        "type": {"kind": "NON_NULL", "name": null, "ofType": {
            "kind": "LIST", "ofType": {"kind": "NON_NULL", "ofType": {"kind": "OBJECT", "name": "Foo"}},
        }},
        "args": [{"name": "a", "type": {"name": "Int"}, "defaultValue": "3"}],
    });
    assert!(query["fields"].as_array().unwrap().contains(&foo), "{query}");
    let all = query["all"].as_array().unwrap();
    assert!(all.contains(&json!({"name": "old", "isDeprecated": true, "deprecationReason": "why", "args": []})));
    let foo = json!({
        "name": "foo", "isDeprecated": false, "deprecationReason": null, "args": [{"name": "a"}, {"name": "old"}],
    });
    assert!(all.contains(&foo), "{all:?}");

    let implementations = json!([{"name": "Bar"}, {"name": "Foo"}]);
    let named = json!({"kind": "INTERFACE", "possibleTypes": implementations, "fields": [{"name": "name"}]});
    assert_eq!(named, data["named"]);
    let both = json!({"kind": "UNION", "possibleTypes": [{"name": "Foo"}, {"name": "Bar"}], "fields": null});
    assert_eq!(both, data["both"]);
    assert_eq!(json!({"interfaces": [{"name": "Named"}], "possibleTypes": null, "__typename": "__Type"}), data["foo"]);
    let color = json!({"kind": "ENUM", "enumValues": [{"name": "RED"}], "all": [
        {"name": "RED", "deprecationReason": null},
        {"name": "GREEN", "deprecationReason": "No longer supported"},
    ]});
    assert_eq!(color, data["color"]);
    let input = json!({"kind": "INPUT_OBJECT", "isOneOf": false, "inputFields": [
        {"name": "x", "defaultValue": "1", "type": {"kind": "NON_NULL", "ofType": {"name": "Int"}}},
        {"name": "y", "defaultValue": null, "type": {"kind": "LIST", "ofType": {"name": "String"}}},
    ]});
    assert_eq!(input, data["input"]);
    assert_eq!(json!({"isOneOf": true}), data["oneOf"]);
    let url = json!({"kind": "SCALAR", "specifiedByURL": "https://example.com", "isOneOf": null});
    assert_eq!(url, data["url"]);
    assert_eq!((json!(null), json!("Query")), (data["missing"].clone(), data["__typename"].clone()));
}

/// Ported from IntrospectionConformanceTest.kt.
#[tokio::test]
async fn introspection_knows_the_root_types() {
    let roots = "{ __schema { queryType { name } mutationType { name } subscriptionType { name } } }";
    let all = "schema { query: Q mutation: M subscription: S }
        type Q { a: Int } type M { a: Int } type S { a: Int }";
    for (sdl, mutation, subscription) in [
        (all, json!({"name": "M"}), json!({"name": "S"})),
        // Types with the default names are no root types here.
        ("schema { query: Q } type Q { a: Int } type Mutation { a: Int }", json!(null), json!(null)),
    ] {
        let expected = json!({"queryType": {"name": "Q"}, "mutationType": mutation, "subscriptionType": subscription});
        assert_eq!(json!({ "__schema": expected }), Setup::new(sdl).data(roots).await);
    }
}

#[tokio::test]
async fn introspection_can_be_disabled() {
    let mut setup = Setup::new("type Query { a: Int }");
    setup.is_introspection_disabled = true;
    assert_eq!(json!({"alias": "Query"}), setup.data("{ alias: __typename }").await);
    assert_eq!(json!({"__typename": "Query", "a": null}), setup.data("{ __typename a }").await);
    for query in ["{ a ... { x: __schema { types { name } } } }", r#"{ __type(name: "Query") { name } }"#] {
        let result = setup.run(query).await;
        assert_eq!(None, result.data);
        assert_eq!(vec![": Introspection has been disabled for this request"], errors(&result));
        assert_eq!(1, result.errors[0].locations.as_ref().unwrap().len());
    }
}

#[tokio::test]
async fn a_resolver_gets_its_required_selections_and_arguments() {
    let sdl = "type Query { user: User greeting: String } type User { first: String full(end: String): String }";
    let setup = Setup::new(sdl)
        .fetch_value("Query.user", json!({"first": "Ada"}))
        .fetch_value("Query.greeting", json!("Hello"))
        .resolver(
            "User.full",
            TestResolver::new(|selector, _| async move {
                let object = (selector.sync_object_value_getter)().await?;
                let query = (selector.sync_query_value_getter)().await?;
                let text = |value: EngineValue| value.to_json().unwrap().as_str().unwrap().to_owned();
                let (greeting, first) = (text(query.get_or_null("greeting")?), text(object.get_or_null("first")?));
                Ok(json!(format!("{greeting} {first}{}", selector.arguments["end"].as_str().unwrap())).into())
            })
            .on_object("User", "first")
            .on_query("greeting"),
        );
    assert_eq!(json!({"user": {"full": "Hello Ada!"}}), setup.data(r#"{ user { full(end: "!") } }"#).await);
}

#[tokio::test]
async fn a_failed_required_field_fails_the_resolver_that_reads_it() {
    let resolver =
        TestResolver::new(
            |selector, _| async move { (selector.sync_object_value_getter)().await?.get_or_null("broken") },
        );
    let setup = Setup::new("type Query { field: String broken: String }")
        .fetch("Query.broken", |_| Err(error("it broke")))
        .resolver("Query.field", resolver.on_object("Query", "broken"));
    let result = setup.run("{ field }").await;
    assert_eq!(json!({"field": null}), data(&result));
    let errors = errors(&result);
    assert!(errors.len() == 1 && errors[0].starts_with("/field: ") && errors[0].contains("it broke"), "{errors:?}");
}

#[tokio::test]
async fn fields_of_a_list_are_resolved_as_one_batch() {
    let batches = Arc::new(Mutex::new(vec![]));
    let seen = batches.clone();
    let resolver = TestResolver::batching(move |selectors| {
        seen.lock().unwrap().push(selectors.len());
        let resolve = |index: usize| match index {
            2 => Err(error("third failed")),
            _ => Ok(json!(format!("bar{index}")).into()),
        };
        (0..selectors.len()).map(resolve).collect()
    });
    let setup = Setup::new("type Query { foo: [Foo] } type Foo { bar: String }")
        .fetch_value("Query.foo", json!([{}, {}, {}, {}]))
        .resolver("Foo.bar", resolver);
    let result = setup.run("{ foo { bar } }").await;
    let expected = json!({"foo": [{"bar": "bar0"}, {"bar": "bar1"}, {"bar": null}, {"bar": "bar3"}]});
    assert_eq!(expected, data(&result));
    assert_eq!(1, result.errors.len());
    assert_eq!(vec![4], *batches.lock().unwrap());
}

const NODES: &str = "type Query { users: [User] user: User } interface Node { id: ID! }
    type User implements Node { id: ID! name: String }";

fn user(id: &str, name: JsonValue) -> Arc<dyn EngineObjectData> {
    let mut user = ResolvedEngineObjectData::builder(object_type(&plain_schema(NODES), "User"));
    user.put("id", json!(id)).put("name", name);
    user.build()
}
/// A resolver that returns references to these users.
fn references(ids: &'static [&'static str]) -> TestResolver {
    TestResolver::new(move |_, context| async move {
        let user = object_type(context.full_schema(), "User");
        let references = ids.iter().map(|id| EngineValue::NodeReference(context.create_node_reference(id, &user)));
        Ok(references.collect::<Vec<_>>().into())
    })
}

#[tokio::test]
async fn references_to_nodes_are_resolved_as_one_batch() {
    let batches = Arc::new(Mutex::new(vec![]));
    let seen = batches.clone();
    let setup = Setup::new(NODES).resolver("Query.users", references(&["1", "2", "1", "3"])).node_resolver(
        TestNodeResolver::batching("User", move |selectors| {
            seen.lock().unwrap().push(selectors.iter().map(|selector| selector.id.clone()).collect::<Vec<_>>());
            let resolve = |id: &str| match id {
                "3" => Err(error("no such user")),
                _ => Ok(user(id, json!(format!("user {id}")))),
            };
            selectors.iter().map(|selector| resolve(&selector.id)).collect()
        }),
    );
    let result = setup.run("{ users { id name } }").await;
    let (first, second) = (json!({"id": "1", "name": "user 1"}), json!({"id": "2", "name": "user 2"}));
    assert_eq!(json!({"users": [first, second, first, null]}), data(&result));
    assert!(errors(&result)[0].contains("no such user"), "{:?}", errors(&result));
    assert_eq!(vec![vec!["1", "2", "3"]], *batches.lock().unwrap());
}

#[tokio::test]
async fn type_checks_can_hide_objects() {
    let checker = TestChecker::new(|_, data| {
        let name = data["key"].get_or_null("name")?.to_json();
        Ok(match name == Some(json!("secret")) {
            true => denied(&error("no access")),
            false => CheckerResult::Success,
        })
    });
    // The query itself does not select what the check needs.
    let setup = Setup::new("type Query { users: [User] } type User { id: Int name: String }")
        .fetch_value("Query.users", json!([{"id": 1, "name": "public"}, {"id": 2, "name": "secret"}]))
        .type_checker("User", checker.requiring("key", "User", "name"));
    let result = setup.run("{ users { id } }").await;
    assert_eq!(json!({"users": [{"id": 1}, null]}), data(&result));
    assert!(errors(&result)[0].starts_with("/users[1]: ") && errors(&result)[0].contains("no access"));
}

#[tokio::test]
async fn abstract_types_select_by_the_actual_type() {
    let sdl = "type Query { named: [Named] } interface Named { name: String }
        type A implements Named { name: String a: Int } type B implements Named { name: String b: Int }";
    let objects = plain_schema(sdl);
    let setup = Setup::new(sdl).resolver(
        "Query.named",
        TestResolver::new(move |_, _| {
            let build = |type_name: &str, field: &str| {
                let mut object = ResolvedEngineObjectData::builder(object_type(&objects, type_name));
                object.put("name", json!(type_name)).put(field, json!(1));
                EngineValue::from(object.build())
            };
            let values = vec![build("A", "a"), build("B", "b")];
            async move { Ok(values.into()) }
        }),
    );
    let data = setup.data("{ named { name ... on A { a } ...B } } fragment B on B { b __typename }").await;
    assert_eq!(json!({"named": [{"name": "A", "a": 1}, {"name": "B", "b": 1, "__typename": "B"}]}), data);
}

#[tokio::test]
async fn skip_and_include_use_variables() {
    let mut setup = Setup::new("type Query { a: Int b: Int c: Int }");
    setup.root = json!({"a": 1, "b": 2, "c": 3});
    setup.variables = json!({"yes": true});
    let query = "query ($yes: Boolean!) { a @skip(if: $yes) b @include(if: $yes) ... @skip(if: $yes) { c } }";
    assert_eq!(json!({"b": 2}), setup.data(query).await);
}

#[tokio::test]
async fn a_request_is_freed_when_it_is_done() {
    let mut users = references(&["1"]).on_query("user { id }");
    users.is_batching = true;
    let setup = Setup::new(NODES)
        .resolver("Query.users", users)
        .node_resolver(TestNodeResolver::batching("User", |selectors| {
            selectors.iter().map(|selector| Ok(user(&selector.id, json!("name")))).collect()
        }));
    assert_eq!(json!({"users": [{"name": "name"}]}), setup.data("{ users { name } }").await);
    let request = Arc::downgrade(&setup.last_request.lock().unwrap().take().unwrap());
    assert_eq!(0, request.strong_count());
}

#[tokio::test]
async fn parent_fields_lead_to_the_object_around() {
    let sdl = "directive @parent on FIELD_DEFINITION
        type Query { company: Company }
        type Company { name: String users: [User] }
        type User { parent: Company @parent profile: Profile companyName: String }
        type Profile { parent: User @parent companyName: String }";
    let text = |data: EngineValue| async move {
        let EngineValue::Object(data) = data else { panic!("not an object") };
        data.fetch_or_null("name").await
    };
    let of_user = TestResolver::new(move |selector, _| async move {
        text((selector.sync_object_value_getter)().await?.get_or_null("parent")?).await
    });
    let of_profile = TestResolver::new(move |selector, _| async move {
        let user = (selector.sync_object_value_getter)().await?.get_or_null("parent")?;
        let EngineValue::Object(user) = user else { panic!("not an object") };
        text(user.fetch_or_null("parent").await?).await
    });
    let mut setup = Setup::new(sdl)
        .resolver("User.companyName", of_user.on_object("User", "parent { name }"))
        .resolver("Profile.companyName", of_profile.on_object("Profile", "parent { parent { name } }"));
    setup.root = json!({"company": {"name": "Airbnb", "users": [{"profile": {}}, {}]}});
    let data = setup.data("{ company { users { companyName profile { companyName parent { companyName } } } } }").await;
    let expected = json!({"company": {"users": [
        {"companyName": "Airbnb", "profile": {"companyName": "Airbnb", "parent": {"companyName": "Airbnb"}}},
        {"companyName": "Airbnb", "profile": null},
    ]}});
    assert_eq!(expected, data);

    // The objects refer to each other, and must still be freed.
    let request = setup.last_request.lock().unwrap().take().unwrap();
    assert_eq!(1, Arc::strong_count(&request));
}

#[tokio::test]
async fn the_check_of_a_type_comes_before_that_of_the_field() {
    let sdl = "type Query { user: User } type User { name: String }";
    let run = |field: Option<&'static str>, ty: Option<&'static str>, user: JsonValue| async move {
        let checker = |message: Option<&str>| match message {
            Some(message) => TestChecker::denying(message),
            None => TestChecker::new(|_, _| Ok(CheckerResult::Success)),
        };
        let setup = Setup::new(sdl)
            .fetch_value("Query.user", user)
            .field_checker("Query.user", checker(field))
            .type_checker("User", checker(ty));
        let result = setup.run("{ user { name } }").await;
        (data(&result)["user"].clone(), errors(&result).join(","))
    };
    let user = || json!({"name": "Ada"});
    assert_eq!((user(), String::new()), run(None, None, user()).await);
    for (field, ty, expected) in [
        (Some("by field"), None, "by field"),
        (None, Some("by type"), "by type"),
        (Some("by field"), Some("by type"), "by type"),
    ] {
        let (data, error) = run(field, ty, user()).await;
        assert!(data.is_null() && error.contains(expected), "{error}");
    }
    // There is no object to check, but the field still is.
    assert_eq!((json!(null), String::new()), run(None, Some("by type"), json!(null)).await);
    assert!(run(Some("by field"), Some("by type"), json!(null)).await.1.contains("by field"));
}

/// A field check alone, on a field whose type could have a check but has none.
#[tokio::test]
async fn a_field_check_is_kept_if_the_actual_type_has_no_check() {
    let sdl = "type Query { named: Named } interface Named { name: String } type A implements Named { name: String }
        type Other { name: String }";
    for actual_type in ["A", "Other"] {
        let objects = plain_schema(sdl);
        let resolver = TestResolver::new(move |_, _| {
            let object = ResolvedEngineObjectData::builder(object_type(&objects, actual_type)).build();
            async move { Ok(EngineValue::from(object)) }
        });
        let setup = Setup::new(sdl).resolver("Query.named", resolver);
        let setup = match actual_type {
            "A" => setup.field_checker("Query.named", TestChecker::denying("by field")),
            _ => setup,
        };
        let result = setup.run("{ named { name } }").await;
        assert_eq!(json!({"named": null}), data(&result));
        let expected = match actual_type {
            "A" => "by field",
            _ => "Runtime Object type 'Other' is not a possible type for 'Named'.",
        };
        assert!(errors(&result)[0].contains(expected), "{:?}", errors(&result));
    }
}

#[tokio::test]
async fn data_for_a_checker_is_not_checked_itself() {
    let checker = TestChecker::new(|_, data| {
        assert_eq!(Some(json!("hidden")), data["key"].get_or_null("secret")?.to_json());
        Ok(CheckerResult::Success)
    });
    let setup = Setup::new("type Query { field: String secret: String }")
        .fetch_value("Query.field", json!("shown"))
        .fetch_value("Query.secret", json!("hidden"))
        .field_checker("Query.secret", TestChecker::denying("no access"))
        .field_checker("Query.field", checker.requiring("key", "Query", "secret"));
    assert_eq!(json!({"field": "shown"}), setup.data("{ field }").await);
}

/// An error of the fetcher does not let a value past the check.
#[tokio::test]
async fn a_value_with_an_error_is_checked() {
    let run = async |value: JsonValue, checker: TestChecker| {
        let setup = Setup::new("type Query { field: String }")
            .fetch("Query.field", move |environment| {
                let errors = vec![environment.error("by fetcher")];
                let data = value.clone().into();
                Ok(crate::runtime::value::Value::Ready(DataFetcherResult { data, errors, ..Default::default() }.into()))
            })
            .field_checker("Query.field", checker);
        let result = setup.run("{ field }").await;
        (data(&result)["field"].clone(), errors(&result))
    };
    let by_fetcher = vec!["/field: by fetcher".to_owned()];
    let by_check = vec!["/field: Exception while fetching data (/field) : by check".to_owned()];
    let allowing = || TestChecker::new(|_, _| Ok(CheckerResult::Success));
    let denying = || TestChecker::denying("by check");
    assert_eq!((json!("partial"), by_fetcher.clone()), run(json!("partial"), allowing()).await);
    assert_eq!((json!(null), by_check), run(json!("partial"), denying()).await);
    // Without a value, there is nothing to guard.
    assert_eq!((json!(null), by_fetcher), run(json!(null), denying()).await);
}

/// Such as a check that needs a field of the object.
#[tokio::test]
async fn a_failed_check_of_an_object_that_turns_out_to_be_null_is_ignored() {
    let resolver = TestResolver::new(|_, context| async move {
        let user = object_type(context.full_schema(), "User");
        // The engine of these tests resolves all such references to null.
        let reference = context.create_root_field_reference(vec!["other".into()], &user, Default::default());
        Ok(EngineValue::RootFieldReference(reference))
    });
    let setup = Setup::new(NODES).resolver("Query.user", resolver);
    let setup = setup.field_checker("Query.user", TestChecker::denying("no access"));
    assert_eq!(json!({"user": null}), setup.data("{ user { name } }").await);
}

#[derive(Default)]
struct Reports(Mutex<Vec<(String, String)>>);
impl ErrorReporter for Reports {
    fn report_resolver_error(&self, _: &Throwable, _: &str, metadata: &Metadata) {
        let (parent, field) = (metadata.parent_type.clone().unwrap(), metadata.field_name.clone().unwrap());
        self.0.lock().unwrap().push((parent, field));
    }
}

#[tokio::test]
async fn fields_that_a_resolver_left_out_are_reported() {
    let sdl = "type Query { result: Result } type Result { value: Int other: Int }";
    for errors_enabled in [false, true] {
        let objects = plain_schema(sdl);
        let resolver = TestResolver::new(move |_, _| {
            let mut result = ResolvedEngineObjectData::builder(object_type(&objects, "Result"));
            result.put("other", EngineValue::Null);
            let result = result.build();
            async move { Ok(EngineValue::from(result)) }
        });
        let reports = Arc::new(Reports::default());
        let mut setup = Setup::new(sdl).resolver("Query.result", resolver);
        setup.missing_field_reporter = reports.clone();
        setup.missing_field_errors_enabled = errors_enabled;
        let result = setup.run("{ result { value other } }").await;
        assert_eq!(json!({"result": {"value": null, "other": null}}), data(&result));
        assert_eq!(vec![("Result".to_owned(), "value".to_owned())], *reports.0.lock().unwrap());
        let expected = "/result/value: Resolver output did not contain requested field `Result.value`";
        assert_eq!(if errors_enabled { vec![expected] } else { vec![] }, errors(&result));
        if errors_enabled {
            let extensions = result.errors[0].extensions.as_ref().unwrap();
            assert_eq!("CORTENQL_RESOLVER_OUTPUT_MISSING_FIELD", extensions["code"]);
        }
    }
}

#[tokio::test]
async fn fields_with_their_own_resolver_are_not_missing() {
    let sdl = "type Query { result: Result } type Result { value: Int }";
    let objects = plain_schema(sdl);
    let resolver = TestResolver::new(move |_, _| {
        let result = ResolvedEngineObjectData::builder(object_type(&objects, "Result")).build();
        async move { Ok(EngineValue::from(result)) }
    });
    let own = TestResolver::new(|_, _| async { Ok(json!(1).into()) });
    let reports = Arc::new(Reports::default());
    let mut setup = Setup::new(sdl).resolver("Query.result", resolver).resolver("Result.value", own);
    setup.missing_field_reporter = reports.clone();
    setup.missing_field_errors_enabled = true;
    assert_eq!(json!({"result": {"value": 1}}), setup.data("{ result { value } }").await);
    assert!(reports.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn failures_of_fields_that_nobody_selected_are_not_in_the_response() {
    let resolver = TestResolver::new(|selector, _| async move {
        // Does not read the field that failed.
        (selector.sync_object_value_getter)().await?.get_or_null("fine")
    });
    let mut setup = Setup::new("type Query { field: Int fine: Int broken: Int! }")
        .fetch("Query.broken", |_| Err(error("it broke")))
        .resolver("Query.field", resolver.on_object("Query", "fine broken"));
    setup.root = json!({"fine": 1});
    assert_eq!(json!({"field": 1}), setup.data("{ field }").await);
}

#[tokio::test]
async fn required_selections_can_require_more_themselves() {
    let add_one = |field: &'static str| {
        TestResolver::new(move |selector, _| async move {
            let value = (selector.sync_object_value_getter)().await?.get_or_null(field)?.to_json().unwrap();
            Ok(json!(value.as_i64().unwrap() + 1).into())
        })
        .on_object("Foo", field)
    };
    let mut setup = Setup::new("type Query { foo: Foo } type Foo { a: Int b: Int c: Int }")
        .resolver("Foo.b", add_one("a"))
        .resolver("Foo.c", add_one("b"));
    setup.root = json!({"foo": {"a": 1}});
    assert_eq!(json!({"foo": {"c": 3}}), setup.data("{ foo { c } }").await);
}

/// The variable needs a field that nothing else selects.
#[tokio::test]
async fn variables_can_come_from_fields() {
    let variables = [SelectionSetVariable::from_query_field("v", "number")];
    let query_selections = parse_selections("Query", "number").unwrap();
    let resolvers = from_selection_set_variables(None, Some(&query_selections), &variables, false, None).unwrap();
    let selections = parse_selections("Foo", "twice(value: $v)").unwrap();
    let mut resolver =
        TestResolver::new(
            |selector, _| async move { (selector.sync_object_value_getter)().await?.get_or_null("twice") },
        );
    resolver.object_selections = Some(Arc::new(RequiredSelectionSet::new(selections, resolvers, false).unwrap()));
    let mut setup = Setup::new("type Query { foo: Foo number: Int } type Foo { field: Int twice(value: Int): Int }")
        .fetch("Foo.twice", |environment| {
            super::execution_test_helpers::value(json!(environment.arguments()["value"].as_i64().unwrap() * 2))
        })
        .resolver("Foo.field", resolver);
    setup.root = json!({"foo": {}, "number": 21});
    assert_eq!(json!({"foo": {"field": 42}}), setup.data("{ foo { field } }").await);
}

#[tokio::test]
async fn required_selections_can_have_a_condition() {
    for is_required in [false, true] {
        let fetches = Arc::new(AtomicUsize::new(0));
        let count = fetches.clone();
        let selections = parse_selections("User", "extra").unwrap();
        let required = RequiredSelectionSet::new(selections, vec![], true).unwrap();
        let condition = move |_: Option<&dyn CortenQLDataFetchingEnvironment>| is_required;
        let required = required.with_execution_condition(Arc::new(condition));
        let checker = TestChecker::new(move |_, data| {
            let extra = data["key"].get_or_null("extra");
            // Data that was not required is missing, rather than null.
            assert_eq!(is_required, extra.is_ok_and(|extra| extra.to_json() == Some(json!(1))));
            Ok(CheckerResult::Success)
        });
        let setup = Setup::new("type Query { user: User } type User { id: Int extra: Int }")
            .fetch_value("Query.user", json!({"id": 1}))
            .fetch("User.extra", move |_| {
                count.fetch_add(1, Ordering::SeqCst);
                super::execution_test_helpers::value(json!(1))
            })
            .type_checker("User", checker.requiring_set("key", required));
        assert_eq!(json!({"user": {"id": 1}}), setup.data("{ user { id } }").await);
        assert_eq!(usize::from(is_required), fetches.load(Ordering::SeqCst));
    }
}

struct FailingFetch(&'static str);
impl Instrumentation for FailingFetch {
    fn begin_fetch_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        match parameters.path().to_string() == self.0 {
            true => Err(error("cannot fetch")),
            false => Ok(None),
        }
    }
}

#[tokio::test]
async fn a_request_fails_if_its_fields_cannot_be_fetched() {
    let mut setup = Setup::new("type Query { foo: Foo list: [Foo] } type Foo { a: Int }");
    setup.root = json!({"foo": {"a": 1}, "list": [{"a": 1}]});
    for path in ["", "/foo", "/list[0]"] {
        setup.instrumentation = Arc::new(FailingFetch(path));
        let failure = setup.try_run("{ foo { a } list { a } }").await.unwrap_err();
        assert!(failure.to_string().contains("cannot fetch"), "{failure}");
    }
}

/// Data that is computed when it is needed.
#[derive(Debug)]
struct LazyData(GraphQLObjectType);
impl EngineObject for LazyData {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.0
    }
}
impl EngineObjectData for LazyData {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        self.fetch_or_null(selection)
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        let value = if selection == "value" { json!(1) } else { json!(null) };
        ready(Ok(value.into())).boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        ready(Ok(vec!["value".into(), "empty".into()])).boxed()
    }
}

#[tokio::test]
async fn fields_missing_from_lazy_data_are_reported() {
    let sdl = "type Query { result: Result } type Result { value: Int empty: Int missing: Int }";
    let result_type = object_type(&plain_schema(sdl), "Result");
    let resolver = TestResolver::new(move |_, _| {
        let data: Arc<dyn EngineObjectData> = Arc::new(LazyData(result_type.clone()));
        async move { Ok(data.into()) }
    });
    let reports = Arc::new(Reports::default());
    let mut setup = Setup::new(sdl).resolver("Query.result", resolver);
    setup.missing_field_reporter = reports.clone();
    let data = setup.data("{ result { value empty missing } }").await;
    assert_eq!(json!({"result": {"value": 1, "empty": null, "missing": null}}), data);
    assert_eq!(vec![("Result".to_owned(), "missing".to_owned())], *reports.0.lock().unwrap());
}

#[tokio::test]
async fn a_request_is_freed_if_a_resolver_returned_its_context() {
    for is_batching in [false, true] {
        let mut resolver = TestResolver::new(|_, context| async move { Ok(EngineValue::Opaque(Arc::new(context))) });
        resolver.is_batching = is_batching;
        let setup = Setup::new("type Query { field: Int }").resolver("Query.field", resolver);
        assert_eq!(1, setup.run("{ field }").await.errors.len());
        let request = setup.last_request.lock().unwrap().take().unwrap();
        assert_eq!(1, Arc::strong_count(&request), "{is_batching}");
    }
}
