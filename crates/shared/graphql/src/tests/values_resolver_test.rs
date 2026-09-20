// Upstream relies on graphql-java for this. The expected results follow its source, version 26.2.
// More cases are in the selection set tests of engine/runtime.
use serde_json::{json, Value};

use super::schema;
use crate::ast_node::parse_document;
use crate::values_resolver::{argument_values, NonNullableValueCoercedAsNullException, OneOfException};

const SDL: &str = r#"
    enum Color { RED GREEN }
    input Point { x: Int! y: Int = 5 }
    input Choice @oneOf { a: Int b: String }
    type Query {
      f(required: Int!, withDefault: Int! = 3, list: [Int!], color: Color, point: Point,
        choice: Choice, choices: [Choice], long: Float): Int
    }
"#;

fn coerce(arguments: &str, variables: Value) -> Result<Value, vd_shared_errors::throwable::Throwable> {
    let schema = schema(SDL);
    let document = parse_document(&format!("{{ f({arguments}) }}")).unwrap();
    let operation = document.definitions[0].as_operation_definition().unwrap();
    let field = operation.selection_set[0].as_field().unwrap();
    let definition = schema.type_field("Query", "f").unwrap();
    let variables = variables.as_object().unwrap();
    argument_values(&schema, &definition.arguments, &field.arguments, variables).map(Value::Object)
}
/// With the required argument, which is left out of the result along with the default.
#[track_caller]
fn assert_coerces(argument: &str, variables: Value, expected: Value) {
    let mut result = coerce(&format!("required: 1, {argument}"), variables).unwrap();
    let result = result.as_object_mut().unwrap();
    assert_eq!((Some(json!(1)), Some(json!(3))), (result.remove("required"), result.remove("withDefault")));
    assert_eq!(expected, Value::Object(result.clone()));
}

#[test]
fn values() {
    assert_coerces("list: 1", json!({}), json!({ "list": [1] }));
    assert_coerces("list: [1, $v]", json!({ "v": 2 }), json!({ "list": [1, 2] }));
    assert_coerces("color: RED", json!({}), json!({ "color": "RED" }));
    assert_coerces("point: {x: 1}", json!({}), json!({ "point": { "x": 1, "y": 5 } }));
    assert_coerces("point: {x: 1, y: $v}", json!({}), json!({ "point": { "x": 1, "y": 5 } }));
    assert_coerces("point: {x: 1, y: null}", json!({}), json!({ "point": { "x": 1, "y": null } }));
    assert_coerces("point: $v", json!({ "v": null }), json!({ "point": null }));
    assert_coerces("point: $v", json!({}), json!({}));
}

#[test]
fn missing_values() {
    let expected = "Argument 'required' has coerced Null value for NonNull type 'Int!'";
    for (argument, variables) in [
        ("color: RED", json!({})),
        ("required: null", json!({})),
        ("required: $v", json!({})),
        ("required: $v", json!({ "v": null })),
    ] {
        let error = coerce(argument, variables).unwrap_err();
        assert!(error.is::<NonNullableValueCoercedAsNullException>());
        assert_eq!(expected, (*error).to_string());
    }
    assert!(coerce("required: 1, withDefault: null", json!({})).is_err());
    assert!(coerce("required: 1, point: {}", json!({})).is_err());
}

#[test]
fn enums() {
    let message = |color: &str| {
        (*coerce(&format!("required: 1, color: {color}"), json!({})).unwrap_err()).to_string()
    };
    assert_eq!("Expected an AST type of 'EnumValue' but it was a 'StringValue'", message(r#""RED""#));
    assert!(message("BLUE").starts_with("Literal value not in allowable values for enum 'Color' - "));
}

#[test]
fn one_of() {
    assert_coerces("choice: {a: 1}", json!({}), json!({ "choice": { "a": 1 } }));
    assert_coerces("choice: $v", json!({ "v": { "b": "x" } }), json!({ "choice": { "b": "x" } }));
    let exactly_one = "Exactly one key must be specified for OneOf type 'Choice'.";
    for (argument, variables, expected) in [
        (r#"choice: {a: 1, b: "x"}"#, json!({}), exactly_one),
        ("choice: {}", json!({}), exactly_one),
        ("choice: {a: 1, b: $v}", json!({}), exactly_one),
        ("choice: {a: null}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choice: {a: $v}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choices: [{a: 1}, {}]", json!({}), exactly_one),
        ("choice: $v", json!({ "v": { "a": 1, "b": "x" } }), exactly_one),
    ] {
        let error = coerce(&format!("required: 1, {argument}"), variables).unwrap_err();
        assert!(error.is::<OneOfException>());
        assert_eq!(expected, (*error).to_string());
    }
}
