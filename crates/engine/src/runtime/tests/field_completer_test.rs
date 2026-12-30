//! Kotlin: `FieldCompleterEnumTest`, `FieldCompleterBypassPolicyCheckTest`, `NullBubblingConformanceTest`
//! and the part of `ExceptionsTest` about lists.
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, errors, Setup, TestChecker};

async fn complete(sdl: &str, json: JsonValue) -> (JsonValue, Vec<String>) {
    let result = Setup::new(sdl).fetch_value("Query.x", json).run("{ x }").await;
    (data(&result), errors(&result))
}

#[tokio::test]
async fn enum_values_must_be_in_the_schema() {
    let sdl = |type_name: &str| format!("type Query {{ x: {type_name} }} enum TestEnum {{ VALUE_A VALUE_B }}");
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

/// Unlike upstream, where the whole list is lost.
#[tokio::test]
async fn a_wrong_item_leaves_the_others() {
    let sdl = |type_name: &str| format!("type Query {{ x: {type_name} }} interface Named {{ name: String }}");
    for (type_name, value, expected, path) in [
        ("[[Int]]", json!([[1], 2, [3]]), json!({"x": [[1], null, [3]]}), "/x[1]: "),
        ("[[[Int]]]", json!([[[1]], [[2], 3]]), json!({"x": [[[1]], [[2], null]]}), "/x[1][1]: "),
        ("[[Int]!]", json!([[1], 2]), json!({"x": null}), "/x[1]: "),
    ] {
        let (data, errors) = complete(&sdl(type_name), value).await;
        assert_eq!(expected, data, "{type_name}");
        assert!(errors[0].starts_with(path) && errors[0].contains("Expected data to be an Iterable"), "{errors:?}");
    }
    let named = Setup::new(&sdl("[Named]")).fetch_value("Query.x", json!([null, "text"]));
    let result = named.run("{ x { name } }").await;
    assert_eq!(json!({"x": [null, null]}), data(&result));
    assert!(errors(&result)[0].starts_with("/x[1]: "), "{:?}", errors(&result));
}

#[tokio::test]
async fn nulls_bubble_up_to_the_next_nullable_value() {
    let sdl = |type_name: &str| format!("type Query {{ x: {type_name} }}");
    let cases = [
        ("Int!", json!(null), JsonValue::Null, "/x"),
        ("[Int!]", json!([0, null, 2]), json!({"x": null}), "/x[1]"),
        ("[Int!]!", json!([0, null, 2]), JsonValue::Null, "/x[1]"),
        ("[Int]!", json!([0, null, 2]), json!({"x": [0, null, 2]}), ""),
        ("[Int]!", json!(null), JsonValue::Null, "/x"),
        ("[[Int!]]", json!([[1], [null]]), json!({"x": [[1], null]}), "/x[1][0]"),
        ("[[Int!]!]", json!([[1], [null]]), json!({"x": null}), "/x[1][0]"),
    ];
    for (type_name, value, expected, path) in cases {
        let (data, errors) = complete(&sdl(type_name), value).await;
        assert_eq!(expected, data, "{type_name}");
        assert_eq!(usize::from(!path.is_empty()), errors.len(), "{type_name} {errors:?}");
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
    let run = |type_name: &str, json: JsonValue| {
        let setup = Setup::new(&format!("type Query {{ x: {type_name} }} enum E {{ A }}")).fetch_value("Query.x", json);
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

    // Values that are there, but cannot be written.
    for (type_name, json, expected) in [
        ("Int!", json!("a"), json!(null)),
        ("E!", json!("B"), json!(null)),
        ("[Int!]!", json!([1, "a"]), json!([1, null])),
    ] {
        let result = run(type_name, json).await;
        assert_eq!((json!({ "x": expected }), 1), (data(&result), result.errors.len()), "{type_name}");
    }
}

/// Upstream has a mode in which `@bypassPolicyCheck` turns off the checks of a field.
#[tokio::test]
async fn a_query_cannot_turn_off_access_checks() {
    let sdl = "directive @bypassPolicyCheck on FIELD
        type Query { field: String users: [User] } type User { name: String }";
    let setup = Setup::new(sdl)
        .fetch_value("Query.field", json!("hello"))
        .fetch_value("Query.users", json!([{"name": "Ada"}]))
        .field_checker("Query.field", TestChecker::denying("permission denied"))
        .type_checker("User", TestChecker::denying("permission denied"));
    let result = setup.run("{ field @bypassPolicyCheck users @bypassPolicyCheck { name } }").await;
    assert_eq!((json!({"field": null, "users": [null]}), 2), (data(&result), result.errors.len()));
}
