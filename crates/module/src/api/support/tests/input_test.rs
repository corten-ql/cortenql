// Ported from InputDataValidatorTest.kt and InputTypeFactoryContractTest.kt
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};
use serde_json::{json, Value};

use super::schema;
use crate::api::support::input_data_validator::validate_fields;
use crate::api::support::input_type_factory::{arguments_input_type, input_object_type};

const SDL: &str = r#"
    directive @both(value: Int) on ARGUMENT_DEFINITION | INPUT_FIELD_DEFINITION
    directive @argumentOnly on ARGUMENT_DEFINITION
    input Payload { value: String = "payload" }
    input Parent { required: [Int!]!  defaulted: Int! = 5  optional: String }
    input Choice @oneOf { byName: String  byCount: Int }
    type Under_Score_Type {
        field_with_underscores(
            payload: [Payload!]! = [] @both(value: 7) @argumentOnly
            count: Int = 42
            nullable: String = null
            absent: String
        ): String
        noArgs: String
    }
    type Query { test: Under_Score_Type }"#;

#[track_caller]
fn assert_input(type_name: &str, data: Value, problem: Option<&str>) {
    let ty = input_object_type(type_name, &schema(SDL)).unwrap();
    let Value::Object(data) = data else { panic!("not an object") };
    let error = validate_fields(&ty, &data).err();
    assert!(error.iter().all(|error| error.is::<IllegalStateException>()));
    assert_eq!(problem, error.map(|error| (*error).to_string()).as_deref());
}

#[test]
fn required_fields() {
    assert_input("Parent", json!({"required": []}), None);
    assert_input("Parent", json!({"required": [], "defaulted": 1, "optional": null, "unknown": null}), None);
    assert_input("Parent", json!({}), Some("Field Parent.required is required"));
    assert_input("Parent", json!({"required": null}), Some("Field Parent.required is required"));
    // The default is only for a missing field.
    assert_input("Parent", json!({"required": [], "defaulted": null}), Some("Field Parent.defaulted is required"));
}

#[test]
fn one_of() {
    assert_input("Choice", json!({"byName": "name"}), None);
    assert_input("Choice", json!({"byName": "name", "unknown": 1}), None);
    let message = "Exactly one field must be set for @oneOf type Choice, but 0 were: []";
    assert_input("Choice", json!({}), Some(message));
    let message = "Exactly one field must be set for @oneOf type Choice, but 2 were: [byName, byCount]";
    assert_input("Choice", json!({"byName": "name", "byCount": null}), Some(message));
    let message = "Field 'byName' for @oneOf type Choice must have a non-null value";
    assert_input("Choice", json!({"byName": null}), Some(message));
}

#[test]
fn arguments_become_an_input_type() {
    let schema = schema(SDL);
    let input = arguments_input_type("Arguments", "Under_Score_Type", "field_with_underscores", &schema).unwrap();
    assert_eq!("Arguments", input.name.as_str());
    let fields: Vec<_> = input.fields.values().map(|field| field.to_string()).collect();
    let expected =
        ["payload: [Payload!]! = [] @both(value: 7)", "count: Int = 42", "nullable: String = null", "absent: String"];
    assert_eq!(expected, fields[..]);
}

#[test]
fn types_and_fields_that_do_not_fit() {
    let schema = schema(SDL);
    let arguments = |ty, field| arguments_input_type("Arguments", ty, field, &schema).unwrap_err();
    for (error, message) in [
        (arguments("Missing", "field"), "Type Missing not in schema."),
        (arguments("Payload", "value"), "Type Payload is not an object type."),
        (arguments("Under_Score_Type", "missing"), "Field Under_Score_Type.missing not found."),
        (arguments("Under_Score_Type", "noArgs"), "No arguments found for field noArgs on type."),
        (input_object_type("Missing", &schema).unwrap_err(), "Type Missing does not exist in schema."),
        (input_object_type("Query", &schema).unwrap_err(), "Type Query is not an input type."),
    ] {
        assert!(error.is::<IllegalArgumentException>());
        assert_eq!(message, (*error).to_string());
    }
}
