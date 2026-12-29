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
    /// Without one, there is an error.
    #[serde(default)]
    output: Option<JsonValue>,
}
fn all_rows() -> Vec<Row> {
    let path = directory("golden").join("scalars.jsonl");
    let text = fs::read_to_string(path).expect("the file exists");
    // Infinity is not JSON. Nothing in Rust can hold it, and the specification forbids it.
    let text =
        text.replace("\"output\":Infinity", "\"output\":null").replace("\"output\":-Infinity", "\"output\":null");
    let rows: Vec<Row> = text.lines().map(|line| serde_json::from_str(line).expect("it is JSON")).collect();
    assert!(rows.len() > 3500, "{}", rows.len());
    rows
}
/// The rows, without those that the port does not need to follow.
fn golden() -> Vec<Row> {
    all_rows().into_iter().filter(|row| !is_date_or_time(row) && !is_text_of_java(row) && !is_left_out(row)).collect()
}
/// These follow RFC 3339 and not Java.
fn is_date_or_time(row: &Row) -> bool {
    matches!(row.scalar.as_str(), "Date" | "DateTime" | "Time")
}
/// A `String` and an `ID` give these as JSON. Java prints a list as `[a, b]`, and 2147483648.0 as 2.147483648E9.
fn is_text_of_java(row: &Row) -> bool {
    let has_own_form = row.input.is_array() || row.input.is_object() || row.input.is_f64();
    has_own_form && matches!(row.scalar.as_str(), "String" | "ID")
}
/// Java also reads digits of other scripts.
fn is_left_out(row: &Row) -> bool {
    row.input == "\u{661}" && !matches!(row.scalar.as_str(), "String" | "ID")
}

/// The messages of errors are not compared, since those of graphql-java name classes of Java.
fn differences(convert: impl Fn(&Row) -> Option<JsonValue>) -> Vec<(String, String)> {
    let mut different = Vec::new();
    for row in golden() {
        let actual = convert(&row);
        let canonical = |value: &Option<JsonValue>| value.as_ref().map(model::canonical);
        if canonical(&actual) != canonical(&row.output) {
            let Row { scalar, operation, input, output } = row;
            different.push((
                format!("{scalar} {operation} {input}"),
                format!("{actual:?}, but graphql-java gives {output:?}"),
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
fn of_engine(row: &Row) -> Option<JsonValue> {
    let scalar = scalar_type(&row.scalar);
    let result = match row.operation.as_str() {
        "parseValue" => scalar.parse_value(&row.input),
        "serialize" => scalar.serialize(&row.input),
        "parseLiteral" => scalar.parse_literal(&literal(&row.input), &Map::new()),
        other => panic!("{other}"),
    };
    result.ok()
}

#[test]
fn the_oracle_follows_graphql_java() {
    let different = differences(of_oracle);
    assert!(different.is_empty(), "{different:#?}");
}

#[test]
fn the_engine_follows_graphql_java() {
    let different = differences(of_engine);
    Known::load().compare("scalar: ", &different);
}

/// Where both leave Java, the inputs of the file are still of use, since the oracle has code of its own.
#[test]
fn the_engine_and_the_oracle_agree_where_they_leave_java() {
    let rows: Vec<Row> = all_rows().into_iter().filter(|row| is_date_or_time(row) || is_text_of_java(row)).collect();
    assert!(rows.len() > 500, "{}", rows.len());
    for row in rows {
        let Row { scalar, operation, input, .. } = &row;
        assert_eq!(of_oracle(&row), of_engine(&row), "{scalar} {operation} {input}");
    }
}
