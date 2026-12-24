// Upstream relies on graphql-java for this. The expected results follow its source, version 26.2.
// More cases are in the selection set tests of engine/runtime.
use serde_json::{json, Value};

use super::schema;
use crate::ast_node::parse_document;
use crate::values_resolver::{
    argument_values, coerce_variable_values, InputMapDefinesTooManyFieldsException, InvalidVariableException,
    NonNullableValueCoercedAsNullException, OneOfException,
};

const SDL: &str = r#"
    enum Color { RED GREEN }
    input Point { x: Int! y: Int = 5 }
    input Choice @oneOf { a: Int b: String }
    type Query {
      f(required: Int!, withDefault: Int! = 3, list: [Int!], color: Color, point: Point,
        choice: Choice, choices: [Choice], table: [[Choice]], long: Float, id: ID): Int
    }
"#;

fn coerce(arguments: &str, variables: Value) -> Result<Value, cortenql_errors::throwable::Throwable> {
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
    let error = coerce("required: 1, list: [1, $v]", json!({ "v": null })).unwrap_err();
    assert_eq!("List item has coerced Null value for NonNull type 'Int!'", (*error).to_string());
    for (point, variables) in [("{}", json!({})), ("{x: $v}", json!({ "v": null }))] {
        let error = coerce(&format!("required: 1, point: {point}"), variables).unwrap_err();
        assert!(error.is::<NonNullableValueCoercedAsNullException>());
        assert_eq!("Field 'x' has coerced Null value for NonNull type 'Int!'", (*error).to_string());
    }
}

#[test]
fn enums() {
    let message = |color: &str| (*coerce(&format!("required: 1, color: {color}"), json!({})).unwrap_err()).to_string();
    assert_eq!("Expected an AST type of 'EnumValue' but it was a 'StringValue'", message(r#""RED""#));
    assert!(message("BLUE").starts_with("Literal value not in allowable values for enum 'Color' - "));
}

#[test]
fn one_of() {
    assert_coerces("choice: {a: 1}", json!({}), json!({ "choice": { "a": 1 } }));
    assert_coerces("choice: $v", json!({ "v": { "b": "x" } }), json!({ "choice": { "b": "x" } }));
    assert_coerces("choices: {a: 1}", json!({}), json!({ "choices": [{ "a": 1 }] }));
    assert_coerces("table: [{a: 1}, null]", json!({}), json!({ "table": [[{ "a": 1 }], null] }));
    let exactly_one = "Exactly one key must be specified for OneOf type 'Choice'.";
    for (argument, variables, expected) in [
        (r#"choice: {a: 1, b: "x"}"#, json!({}), exactly_one),
        ("choice: {}", json!({}), exactly_one),
        ("choice: {a: 1, b: $v}", json!({}), exactly_one),
        ("choice: {a: null}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choice: {a: $v}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choices: [{a: 1}, {}]", json!({}), exactly_one),
        ("choices: {a: null}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choices: {a: $v}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choices: {a: 1, b: $v}", json!({}), exactly_one),
        ("choices: $v", json!({ "v": [{ "a": null }] }), "OneOf type field 'Choice.a' must be non-null."),
        ("table: {a: null}", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("table: [{a: 1}, {a: null}]", json!({}), "OneOf type field 'Choice.a' must be non-null."),
        ("choice: $v", json!({ "v": { "a": 1, "b": "x" } }), exactly_one),
    ] {
        let error = coerce(&format!("required: 1, {argument}"), variables).unwrap_err();
        assert!(error.is::<OneOfException>());
        assert_eq!(expected, (*error).to_string());
    }
}

fn coerce_variables(definitions: &str, raw: Value) -> Result<Value, cortenql_errors::throwable::Throwable> {
    let schema = schema(SDL);
    let document = parse_document(&format!("query({definitions}) {{ __typename }}")).unwrap();
    let operation = document.definitions[0].as_operation_definition().unwrap();
    let definitions = operation.variables.iter().map(|definition| &**definition);
    coerce_variable_values(&schema, definitions, raw.as_object().unwrap()).map(Value::Object)
}

#[test]
fn variables() {
    for (definitions, raw, expected) in [
        ("$v: Int", json!({}), json!({})),
        ("$v: Int", json!({ "v": null }), json!({ "v": null })),
        ("$v: Int = 1", json!({}), json!({ "v": 1 })),
        ("$v: Int = 1", json!({ "v": null }), json!({ "v": null })),
        ("$v: Int! = 1", json!({}), json!({ "v": 1 })),
        ("$v: Int = null", json!({}), json!({ "v": null })),
        ("$v: Int", json!({ "v": 1, "other": 2 }), json!({ "v": 1 })),
        ("$v: ID", json!({ "v": 1 }), json!({ "v": "1" })),
        ("$v: [Int!]", json!({ "v": 1 }), json!({ "v": [1] })),
        ("$v: [[Int]]", json!({ "v": [1, [2, null], null] }), json!({ "v": [[1], [2, null], null] })),
        ("$v: Color", json!({ "v": "RED" }), json!({ "v": "RED" })),
        ("$v: [Color] = RED", json!({}), json!({ "v": ["RED"] })),
        ("$v: Point", json!({ "v": { "x": 1 } }), json!({ "v": { "x": 1, "y": 5 } })),
        ("$v: Point", json!({ "v": { "y": null, "x": 1 } }), json!({ "v": { "x": 1, "y": null } })),
        ("$v: Choice", json!({ "v": { "b": "x" } }), json!({ "v": { "b": "x" } })),
    ] {
        assert_eq!(coerce_variables(definitions, raw).unwrap(), expected, "{definitions}");
    }
}

#[test]
fn invalid_variables() {
    let null = "Variable 'v' has coerced Null value for NonNull type 'Int!'";
    for (definitions, raw, expected) in [
        ("$v: Int!", json!({}), null),
        ("$v: Int!", json!({ "v": null }), null),
        ("$v: Int! = 1", json!({ "v": null }), null),
        ("$v: [Int!]", json!({ "v": [null] }), "Coerced Null value for NonNull type 'Int!'"),
        ("$v: Point", json!({ "v": {} }), "Field 'x' has coerced Null value for NonNull type 'Int!'"),
        ("$v: Point", json!({ "v": { "x": null } }), "Field 'x' has coerced Null value for NonNull type 'Int!'"),
        (
            "$v: Point",
            json!({ "v": "x" }),
            "Expected type 'Map' but was 'String'. Variables for input objects must be an instance of type 'Map'.",
        ),
        ("$v: Color", json!({ "v": "BLUE" }), "Invalid input for enum 'Color'. No value found for name 'BLUE'"),
        ("$v: String", json!({ "v": 1 }), "Expected a String input, but it was a 'Integer'"),
        ("$v: Boolean", json!({ "v": "true" }), "Expected a Boolean input, but it was a 'String'"),
        ("$v: Float", json!({ "v": "1.2" }), "Expected a Number input, but it was a 'String'"),
    ] {
        let error = coerce_variables(definitions, raw).unwrap_err();
        assert!(error.is::<InvalidVariableException>(), "{definitions}");
        assert_eq!(format!("Variable 'v' has an invalid value: {expected}"), (*error).to_string());
    }
    // These do not name the variable.
    let error = coerce_variables("$v: Point", json!({ "v": { "x": 1, "z": 1 } })).unwrap_err();
    assert!(error.is::<InputMapDefinesTooManyFieldsException>());
    let expected = "The variables input contains a field name 'z' that is not defined for input object type 'Point' ";
    assert_eq!(expected, (*error).to_string());
    for (value, expected) in [
        (json!({}), "Exactly one key must be specified for OneOf type 'Choice'."),
        (json!({ "a": 1, "b": "x" }), "Exactly one key must be specified for OneOf type 'Choice'."),
        (json!({ "a": null }), "OneOf type field 'Choice.a' must be non-null."),
    ] {
        for (definitions, value) in [("$v: Choice!", value.clone()), ("$v: [Choice]", json!([value]))] {
            let error = coerce_variables(definitions, json!({ "v": value })).unwrap_err();
            assert!(error.is::<OneOfException>());
            assert_eq!(expected, (*error).to_string());
        }
    }
}
