//! The scalars against `golden/scalars.jsonl`, which has what graphql-java does. Both the engine and oracle A have
//! to agree with it, so this is also what makes the oracle's own rules trustworthy.
use std::fs;

use apollo_compiler::ast::Value as Literal;
use apollo_compiler::parser::Parser;
use cortenql_conformance::corpus::{directory, Known};
use cortenql_conformance_model::case::InputValue;
use cortenql_conformance_model::scalars as model;
use cortenql_graphql::scalars::scalar_type;
use serde::Deserialize;
use serde_json::{Map, Value as JsonValue};

#[derive(Deserialize)]
struct Row {
    scalar: String,
    operation: String,
    input: JsonValue,
    #[serde(default)]
    output: Option<JsonValue>,
    #[serde(default)]
    error: String,
}
fn all_rows() -> Vec<Row> {
    let path = directory("golden").join("scalars.jsonl");
    let text = fs::read_to_string(path).expect("the file exists");
    // Infinity is not JSON. Nothing in Rust can hold it, and the specification forbids it.
    let text = text.replace("\"output\":Infinity", "\"error\":\"\"").replace("\"output\":-Infinity", "\"error\":\"\"");
    let rows: Vec<Row> = text.lines().map(|line| serde_json::from_str(line).expect("it is JSON")).collect();
    assert!(rows.len() > 3500, "{}", rows.len());
    rows
}
/// The rows, without those that the port does not need to follow.
fn golden() -> Vec<Row> {
    all_rows().into_iter().filter(|row| !is_date_or_time(row) && !is_left_out(row)).collect()
}
/// These follow RFC 3339 and not Java.
fn is_date_or_time(row: &Row) -> bool {
    matches!(row.scalar.as_str(), "Date" | "DateTime" | "Time")
}
fn is_left_out(row: &Row) -> bool {
    let is_text = matches!(row.scalar.as_str(), "String" | "ID");
    // Java prints a double in its own way, and JSON has no doubles: 2147483648.0 is 2.147483648E9.
    let is_large = row.input.as_f64().is_some_and(|value| value.abs() >= 1e7) && row.input.to_string().contains('.');
    // `BigDecimal` also reads digits of other scripts.
    is_text && is_large || row.input == "\u{661}" && !is_text
}

/// What a row of this kind gives. An error can come without its message, which is then not compared.
type Converted = Result<JsonValue, Option<String>>;

fn differences(convert: impl Fn(&Row) -> Converted) -> Vec<(String, String)> {
    let mut different = Vec::new();
    for row in golden() {
        let actual = convert(&row);
        let is_same = match (&actual, &row.output) {
            (Ok(value), Some(output)) => model::canonical(value) == model::canonical(output),
            (Err(Some(message)), None) => {
                // The generator had other lists and maps than JSON gives.
                let expected = row.error.replace("'List12'", "'ArrayList'").replace("'Map1'", "'LinkedHashMap'");
                expected.is_empty() || *message == expected
            }
            (Err(None), None) => true,
            _ => false,
        };
        if !is_same {
            let Row { scalar, operation, input, output, error } = row;
            // All literals of these have the same message, so one name is enough.
            let is_big_literal = scalar.starts_with("Big") && operation == "parseLiteral" && actual.is_err();
            let input = if is_big_literal && output.is_none() { "message".into() } else { input };
            different.push((
                format!("{scalar} {operation} {input}"),
                format!("{actual:?}, but graphql-java gives {output:?} {error}"),
            ));
        }
    }
    different
}
fn literal(text: &JsonValue) -> Literal {
    let document = format!("{{ x(a: {}) }}", text.as_str().expect("a literal is text"));
    let document = Parser::new().parse_ast(document, "literal").expect("it is valid");
    let operation = document.definitions[0].as_operation_definition().expect("it is one");
    (*operation.selection_set[0].as_field().expect("it is one").arguments[0].value).clone()
}
/// What oracle A gives for the input of the row. `None` if it does not fit.
fn of_oracle(row: &Row) -> Option<JsonValue> {
    match row.operation.as_str() {
        "parseValue" => model::from_variable(&row.scalar, &row.input),
        "serialize" => model::to_response(&row.scalar, &row.input),
        "parseLiteral" => model::from_literal(&row.scalar, &InputValue::from_ast(&literal(&row.input)), &Map::new()),
        other => panic!("{other}"),
    }
}
/// What the engine gives for it.
fn of_engine(row: &Row) -> Result<JsonValue, String> {
    let scalar = scalar_type(&row.scalar);
    let result = match row.operation.as_str() {
        "parseValue" => scalar.parse_value(&row.input),
        "serialize" => scalar.serialize(&row.input),
        "parseLiteral" => scalar.parse_literal(&literal(&row.input), &Map::new()),
        other => panic!("{other}"),
    };
    result.map_err(|error| error.to_string())
}

#[test]
fn the_oracle_follows_graphql_java() {
    let different = differences(|row| of_oracle(row).ok_or(None));
    assert!(different.is_empty(), "{different:#?}");
}

#[test]
fn the_engine_follows_graphql_java() {
    let different = differences(|row| of_engine(row).map_err(Some));
    Known::load().compare("scalar: ", &different);
}

/// The oracle has its own code for RFC 3339, so the inputs of the file are still of use.
#[test]
fn the_engine_and_the_oracle_read_the_same_dates_and_times() {
    let rows: Vec<Row> = all_rows().into_iter().filter(is_date_or_time).collect();
    assert!(rows.len() > 500, "{}", rows.len());
    for row in rows {
        let Row { scalar, operation, input, .. } = &row;
        assert_eq!(of_oracle(&row), of_engine(&row).ok(), "{scalar} {operation} {input}");
    }
}
