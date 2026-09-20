//! Kotlin: `FieldCompleterEnumTest`, `FieldCompleterBypassPolicyCheckTest`, `NullBubblingConformanceTest`
//! and the part of `ExceptionsTest` about lists.
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, errors, Setup, TestChecker};
use super::mock_registry::MockRegistry;

async fn complete(sdl: &str, json: JsonValue) -> (JsonValue, Vec<String>) {
    let result = Setup::new(sdl).fetch_value("Query.x", json).run("{ x }").await;
    (data(&result), errors(&result))
}

#[tokio::test]
async fn enum_values_must_be_in_the_schema() {
    let sdl = |ty: &str| format!("type Query {{ x: {ty} }} enum TestEnum {{ VALUE_A VALUE_B }}");
    for valid in [json!(null), json!("VALUE_A")] {
        assert_eq!((json!({"x": valid}), vec![]), complete(&sdl("TestEnum"), valid).await);
    }
    let list = json!(["VALUE_A", "VALUE_B", "VALUE_A"]);
    assert_eq!((json!({"x": list}), vec![]), complete(&sdl("[TestEnum]"), list).await);

    let (data, errors) = complete(&sdl("TestEnum"), json!("OTHER")).await;
    assert_eq!(json!({"x": null}), data);
    assert!(errors[0].contains("Invalid enum value 'OTHER' for type 'TestEnum'"), "{errors:?}");

    let (data, errors) = complete(&sdl("TestEnum"), json!(42)).await;
    assert_eq!(json!({"x": null}), data);
    assert!(errors[0].contains("Invalid input for enum 'TestEnum'. Unknown value '42'"), "{errors:?}");

    let (data, errors) = complete(&sdl("[TestEnum]"), json!(["VALUE_A", "OTHER", "VALUE_B"])).await;
    assert_eq!(json!({"x": ["VALUE_A", null, "VALUE_B"]}), data);
    assert!(errors[0].starts_with("/x[1]: "), "{errors:?}");

    let (data, errors) = complete(&sdl("TestEnum!"), json!(null)).await;
    assert_eq!((JsonValue::Null, 1), (data, errors.len()));
}

#[tokio::test]
async fn scalars_are_coerced() {
    assert_eq!(json!({"x": 1}), complete("type Query { x: Int }", json!("1")).await.0);
    let (data, errors) = complete("type Query { x: Int }", json!("text")).await;
    assert_eq!(json!({"x": null}), data);
    assert!(errors[0].starts_with("/x: ") && errors[0].contains("Int"), "{errors:?}");
}

#[tokio::test]
async fn a_list_field_needs_a_list() {
    let (data, errors) = complete("type Query { x: [String] }", json!("not-a-list")).await;
    assert_eq!(json!({"x": null}), data);
    assert!(errors[0].contains("Expected data to be an Iterable"), "{errors:?}");
}

#[tokio::test]
async fn nulls_bubble_up_to_the_next_nullable_value() {
    let sdl = |ty: &str| format!("type Query {{ x: {ty} }}");
    let cases = [
        ("Int!", json!(null), JsonValue::Null, "/x"),
        ("[Int!]", json!([0, null, 2]), json!({"x": null}), "/x[1]"),
        ("[Int!]!", json!([0, null, 2]), JsonValue::Null, "/x[1]"),
        ("[Int]!", json!([0, null, 2]), json!({"x": [0, null, 2]}), ""),
        ("[Int]!", json!(null), JsonValue::Null, "/x"),
        ("[[Int!]]", json!([[1], [null]]), json!({"x": [[1], null]}), "/x[1][0]"),
        ("[[Int!]!]", json!([[1], [null]]), json!({"x": null}), "/x[1][0]"),
    ];
    for (ty, value, expected, path) in cases {
        let (data, errors) = complete(&sdl(ty), value).await;
        assert_eq!(expected, data, "{ty}");
        assert_eq!(usize::from(!path.is_empty()), errors.len(), "{ty} {errors:?}");
        if let Some(error) = errors.first() {
            assert!(error.starts_with(&format!("{path}: The field at path '{path}' was declared as a non null type")));
        }
    }
    // Through objects, with a sibling that is fine.
    let sdl = "type Query { foo: Foo other: Int } type Foo { bars: [Bar] needed: [Bar!]! } type Bar { x: Int! }";
    let mut setup = Setup::new(sdl);
    setup.root = json!({"other": 1, "foo": {"bars": [{"x": 1}, {}], "needed": [{"x": 1}, {}]}});
    let result = setup.run("{ foo { bars { x } } other }").await;
    assert_eq!(json!({"foo": {"bars": [{"x": 1}, null]}, "other": 1}), data(&result));
    let result = setup.run("{ foo { bars { x } needed { x } } other }").await;
    assert_eq!(json!({"foo": null, "other": 1}), data(&result));
}

#[tokio::test]
async fn each_response_key_has_its_own_error() {
    let result = Setup::new("type Query { x: Int! }").fetch_value("Query.x", json!(null)).run("{ a: x, x }").await;
    assert_eq!(JsonValue::Null, data(&result));
    assert_eq!(2, result.errors.len());
}

#[tokio::test]
async fn bubbling_can_be_turned_off() {
    let query = "query @experimental_disableErrorPropagation { x }";
    let run = |ty: &str, json: JsonValue| {
        let setup = Setup::new(&format!("type Query {{ x: {ty} }}")).fetch_value("Query.x", json);
        async move { setup.run(query).await }
    };
    let result = run("Int!", json!(null)).await;
    assert_eq!((json!({"x": null}), 1), (data(&result), result.errors.len()));
    let result = run("[Int!]", json!([0, null, 2])).await;
    assert_eq!((json!({"x": [0, null, 2]}), 1), (data(&result), result.errors.len()));
    assert!(errors(&result)[0].contains("has wrongly returned a null value"));

    let setup = Setup::new("type Query { x: Int! }").fetch("Query.x", |_| Err(error("TEST ERROR")));
    let result = setup.run(query).await;
    assert_eq!((json!({"x": null}), 1), (data(&result), result.errors.len()));
    assert!(errors(&result)[0].contains("TEST ERROR"));
}

#[tokio::test]
async fn a_directive_can_bypass_access_checks() {
    let run = |is_enabled: bool, query: &'static str, checked: &'static str, required: MockRegistry| async move {
        let sdl = "directive @bypassPolicyCheck on FIELD type Query { field: String helper: String items: [String] }";
        let mut setup = Setup::new(sdl)
            .fetch_value("Query.field", json!("hello"))
            .fetch_value("Query.helper", json!("internal helper value"))
            .field_checker(checked, TestChecker::denying("permission denied"))
            .required(required);
        setup.bypass_policy_check_directive_enabled = is_enabled;
        let result = setup.run(query).await;
        (data(&result)["field"].clone(), result.errors.len())
    };
    let none = MockRegistry::default;
    let helper = none().field_resolver("Query.field", "helper @bypassPolicyCheck", vec![]);
    assert_eq!((json!("hello"), 0), run(true, "{ field }", "Query.helper", helper).await);
    assert_eq!((json!("hello"), 0), run(true, "{ field @bypassPolicyCheck }", "Query.field", none()).await);
    assert_eq!((json!(null), 1), run(true, "{ field }", "Query.field", none()).await);
    assert_eq!((json!(null), 1), run(false, "{ field @bypassPolicyCheck }", "Query.field", none()).await);
}

#[tokio::test]
async fn bypassing_the_checks_of_a_list_includes_its_items() {
    let sdl = "directive @bypassPolicyCheck on FIELD type Query { users: [User] } type User { name: String }";
    let users = json!([{"name": "Ada"}]);
    let mut setup = Setup::new(sdl)
        .fetch_value("Query.users", users.clone())
        .type_checker("User", TestChecker::denying("permission denied"));
    setup.bypass_policy_check_directive_enabled = true;
    assert_eq!(json!({"users": users}), setup.data("{ users @bypassPolicyCheck { name } }").await);
    assert_eq!(json!({"users": [null]}), data(&setup.run("{ users { name } }").await));
}
