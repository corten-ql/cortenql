// Upstream passes Java objects for dates and enums. Here they are text, and it stays as it is.
use cortenql_graphql::ast_node::parse_document;
use cortenql_graphql::values_resolver::coerce_variable_values;
use serde_json::{json, Value};

use super::schema;
use crate::runtime::execution::legacy_input_interceptor::legacy_input_interceptor;

const SDL: &str = "enum Enum { A B } input In { flag: Boolean } type Query { x(f: Float, s: String, b: Boolean): Int }";

fn coerce(ty: &str, value: Value) -> Option<Value> {
    let document = parse_document(&format!("query($v: {ty}) {{ x }}")).unwrap();
    let operation = document.definitions[0].as_operation_definition().unwrap();
    let definitions = operation.variables.iter().map(|definition| &**definition);
    let raw = json!({ "v": value });
    let schema = schema(SDL);
    let result =
        coerce_variable_values(schema.schema(), definitions, raw.as_object().unwrap(), Some(legacy_input_interceptor));
    result.ok().map(|values| values["v"].clone())
}

#[test]
fn accepts_legacy_values() {
    for (ty, value, expected) in [
        ("DateTime", json!("1970-01-01T00:00:00Z"), json!("1970-01-01T00:00:00Z")),
        ("DateTime!", json!("1970-01-01T00:00:00.123456Z"), json!("1970-01-01T00:00:00.123456Z")),
        ("DateTime", json!(null), json!(null)),
        ("Long", json!(0), json!(0)),
        ("Long", json!(i64::MAX), json!(i64::MAX)),
        ("Long!", json!("9223372036854775807"), json!(i64::MAX)),
        ("Enum", json!("A"), json!("A")),
        ("Int", json!("0"), json!(0)),
        ("Int", json!("1.0"), json!(1)),
        ("Boolean", json!("True"), json!(true)),
        ("Boolean", json!("false"), json!(false)),
        ("Boolean", json!(0), json!(false)),
        ("Boolean", json!(2.5), json!(true)),
        ("Float", json!("1.2"), json!(1.2)),
        ("String", json!(1), json!("1")),
        ("String", json!([1, "a"]), json!("[1, a]")),
        ("[Boolean!]!", json!("true"), json!([true])),
        ("In", json!({ "flag": "true" }), json!({ "flag": true })),
    ] {
        assert_eq!(coerce(ty, value.clone()), Some(expected), "{ty} {value}");
    }
}

#[test]
fn leaves_other_values_alone() {
    for (ty, value) in [
        ("Boolean", json!("1")),
        ("Boolean", json!([])),
        ("Int", json!("1.5")),
        ("Int", json!("2147483648")),
        ("Int", json!(true)),
        ("Float", json!("x")),
        ("Float", json!(true)),
        ("Long", json!("x")),
        ("Enum", json!("C")),
        ("DateTime", json!("x")),
    ] {
        assert_eq!(coerce(ty, value.clone()), None, "{ty} {value}");
    }
}
