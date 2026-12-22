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
/// The rows, without those that the port does not need to follow.
fn golden() -> Vec<Row> {
    let path = directory("golden").join("scalars.jsonl");
    let text = fs::read_to_string(path).expect("the file exists");
    // Infinity is not JSON. Nothing in Rust can hold it, and the specification forbids it.
    let text = text.replace("\"output\":Infinity", "\"error\":\"\"").replace("\"output\":-Infinity", "\"error\":\"\"");
    let rows: Vec<Row> = text.lines().map(|line| serde_json::from_str(line).expect("it is JSON")).collect();
    assert!(rows.len() > 5000, "{}", rows.len());
    rows.into_iter().filter(|row| !is_left_out(row)).collect()
}
fn is_left_out(row: &Row) -> bool {
    let is_text = matches!(row.scalar.as_str(), "String" | "ID");
    // Java prints a double in its own way, and JSON has no doubles: 2147483648.0 is 2.147483648E9.
    let is_large = row.input.as_f64().is_some_and(|value| value.abs() >= 1e7) && row.input.to_string().contains('.');
    // `BigDecimal` also reads digits of other scripts.
    is_text && is_large || row.input == "\u{661}" && !is_text
}

/// The same value for the same date or time, however it is written: as Java prints an internal value, or as it was
/// sent.
fn same_form(scalar: &str, value: &JsonValue) -> String {
    match (scalar, value.as_str()) {
        ("DateTime" | "Time", Some(_)) => match model::shortest_time(scalar, value) {
            Some(text) => text,
            None => value.to_string(),
        },
        _ => model::canonical(value),
    }
}
/// What a row of this kind gives. An error can come without its message, which is then not compared.
type Converted = Result<JsonValue, Option<String>>;

fn differences(convert: impl Fn(&Row) -> Option<Converted>) -> Vec<(String, String)> {
    let mut different = Vec::new();
    for row in golden() {
        let Some(actual) = convert(&row) else { continue };
        let is_same = match (&actual, &row.output) {
            (Ok(value), Some(output)) => same_form(&row.scalar, value) == same_form(&row.scalar, output),
            (Err(Some(message)), None) => {
                // The generator had other lists and maps than JSON gives, and the JDK says more about a date.
                let expected = row.error.replace("'List12'", "'ArrayList'").replace("'Map1'", "'LinkedHashMap'");
                let before_detail = |text: &str| text.split_inclusive("could not be parsed").next().map(str::to_owned);
                expected.is_empty() || before_detail(message) == before_detail(&expected)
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
#[test]
fn the_oracle_follows_graphql_java() {
    let different = differences(|row| {
        let value = match row.operation.as_str() {
            "variable" => model::from_variable(&row.scalar, &row.input),
            "serialize" => model::to_response(&row.scalar, &row.input),
            "parseLiteral" => {
                model::from_literal(&row.scalar, &InputValue::from_ast(&literal(&row.input)), &Map::new())
            }
            _ => return None,
        };
        Some(value.ok_or(None))
    });
    assert!(different.is_empty(), "{different:#?}");
}

#[test]
fn the_engine_follows_graphql_java() {
    let different = differences(|row| {
        let scalar = scalar_type(&row.scalar);
        let result = match row.operation.as_str() {
            "parseValue" => scalar.parse_value(&row.input),
            "serialize" => scalar.serialize(&row.input),
            "parseLiteral" => scalar.parse_literal(&literal(&row.input), &Map::new()),
            // What `legacy_input_interceptor` of the engine does. `tests/spec.rs` sends variables through it.
            "variable" if row.scalar == "DateTime" => scalar.serialize(&row.input).and_then(|v| scalar.parse_value(&v)),
            "variable" => scalar.parse_value(&scalar.migrate_legacy_value(&row.input)),
            other => panic!("{other}"),
        };
        let message = |error: &str| error.trim_start_matches("CoercingException: ").to_owned();
        Some(result.map_err(|error| Some(message(&error.to_string()))))
    });
    Known::load().compare("scalar: ", &different);
}
