use cortenql_errors::error::Error;
use serde_json::{json, Map, Value as JsonValue};

use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::scalars::*;
use crate::tests::value_extensions_test::literal;

fn number(text: &str) -> JsonValue {
    serde_json::from_str(text).unwrap()
}

fn parse_literal(scalar: &ScalarType, text: &str) -> Result<JsonValue, Error> {
    scalar.parse_literal(&literal(text), &Map::new())
}

fn to_literal(scalar: &ScalarType, input: JsonValue) -> String {
    scalar.value_to_literal(&input).unwrap().to_string()
}

#[track_caller]
fn assert_fails(result: Result<JsonValue, Error>, stage: CoercionStage, message: &str) {
    let error = result.expect_err("should be rejected");
    let coercion = error.downcast_ref::<CoercionError>().unwrap();
    assert_eq!(coercion.stage, stage);
    assert!(coercion.message.contains(message), "'{message}' should be in: {error}");
}

#[test]
fn standard_scalars() {
    let mut names: Vec<&str> = CORTENQL_STANDARD_SCALARS.iter().map(|scalar| scalar.name).collect();
    let mut defaults = DEFAULT_SCALARS.to_vec();
    names.sort_unstable();
    defaults.sort_unstable();
    assert_eq!(names, defaults, "every schema declares exactly these");
    assert_eq!(scalar_type("Long"), &LONG);
    assert_eq!(scalar_type("ID"), &ID);
    assert_eq!(scalar_type("SomethingCustom"), &JSON);
}

// ---- JSON ----

#[test]
fn json_literals() {
    let variables = json!({ "input": ["value", null], "nullable": null });
    let parse = |text: &str| JSON.parse_literal(&literal(text), variables.as_object().unwrap()).unwrap();
    assert_eq!(parse("[1, null]"), json!([1, null]));
    assert_eq!(
        parse(r#"{ list: [1, null, { kind: ENUM, text: "value", yes: true, number: 1.5 }], variable: $input }"#),
        json!({
            "list": [1, null, { "kind": "ENUM", "text": "value", "yes": true, "number": 1.5 }],
            "variable": ["value", null],
        })
    );
    assert_eq!(
        parse("{ outer: [{ value: $input }, $nullable] }"),
        json!({ "outer": [{ "value": ["value", null] }, null] })
    );
    assert_eq!(parse("123456789012345678901234567890").to_string(), "123456789012345678901234567890");
}

#[test]
fn json_values_are_unchanged() {
    let external = json!({ "list": [1, null, true, 1.25], "not-a-name": "x" });
    assert_eq!(JSON.parse_value(&external).unwrap(), external);
    assert_eq!(JSON.serialize(&external).unwrap(), external);
    let literal = JSON.value_to_literal(&external).unwrap();
    assert_eq!(JSON.parse_literal(&literal, &Map::new()).unwrap(), external);
}

/// Otherwise a key could look like the end of the argument and more fields after it.
#[test]
fn json_keys_that_are_not_names_are_quoted() {
    let keys = ["not-a-name", "", "a: 1}) secret f(x: {b", "\"a\"", "line\nbreak\\", "ü"];
    for key in keys {
        let external = json!({ key: { key: 1 }, "name": 2 });
        let literal = JSON.value_to_literal(&external).unwrap();
        let quoted = json!(key).to_string();
        assert_eq!(format!("{{{quoted}: {{{quoted}: 1}}, name: 2}}"), literal.serialize().no_indent().to_string());
        assert_eq!(JSON.parse_literal(&literal, &Map::new()).unwrap(), external);
    }
}

// ---- Long ----

fn valid_longs() -> Vec<(JsonValue, i64)> {
    vec![
        (json!("42"), 42),
        (json!("42.0000"), 42),
        (json!("4.2e1"), 42),
        (json!("+42"), 42),
        (json!(42.0), 42),
        (json!(42), 42),
        (json!("-1"), -1),
        (json!("0.0"), 0),
        (json!(100), 100),
        (json!(12345678910i64), 12345678910),
        (json!(i64::MAX), i64::MAX),
        (json!(i64::MIN), i64::MIN),
    ]
}

fn invalid_longs() -> Vec<JsonValue> {
    vec![
        json!(""),
        json!("not a number "),
        json!("42.3"),
        json!(42.3),
        number("9223372036854775808"),
        number("-9223372036854775809"),
        json!("1e2000000000"),
        json!([1, 2, 3]),
        json!({}),
        json!(true),
    ]
}

#[test]
fn long_values() {
    for (input, expected) in valid_longs() {
        assert_eq!(LONG.serialize(&input).unwrap(), json!(expected.to_string()), "{input}");
        assert_eq!(LONG.parse_value(&input).unwrap(), json!(expected), "{input}");
        assert_eq!(to_literal(&LONG, input), expected.to_string());
    }
    for input in invalid_longs() {
        assert_fails(LONG.serialize(&input), CoercionStage::Serialize, "converted to type 'Long'");
        assert_fails(LONG.parse_value(&input), CoercionStage::ParseValue, "converted to type 'Long'");
        assert!(LONG.value_to_literal(&input).is_err());
    }
}

#[test]
fn long_literals() {
    for (text, expected) in [
        (r#""12345""#, 12345),
        (r#""-1""#, -1),
        ("12345", 12345),
        ("9223372036854775807", i64::MAX),
        ("-9223372036854775808", i64::MIN),
    ] {
        assert_eq!(parse_literal(&LONG, text).unwrap(), json!(expected));
    }
    for (text, message) in [
        ("9223372036854775808", "Expected value to be in the Long range"),
        ("-9223372036854775809", "Expected value to be in the Long range"),
        (r#""not-a-number""#, "Expected value to be a Long"),
        ("42.3", "Expected an integer or a string, but it was a decimal number"),
        ("true", "Expected an integer or a string, but it was a boolean"),
    ] {
        assert_fails(parse_literal(&LONG, text), CoercionStage::ParseLiteral, message);
    }
}

// ---- Dates and times (RFC 3339) ----

#[test]
fn date_times() {
    for (input, serialized) in [
        ("2023-06-15T10:30:00Z", "2023-06-15T10:30:00.000Z"),
        ("2023-06-15t10:30:00z", "2023-06-15T10:30:00.000Z"),
        ("2023-06-15 10:30:00Z", "2023-06-15T10:30:00.000Z"),
        ("2023-06-15T10:30:00.123456789+02:00", "2023-06-15T10:30:00.123+02:00"),
        ("2023-06-15T10:30:00.5-05:30", "2023-06-15T10:30:00.500-05:30"),
        ("2024-02-29T23:59:59+00:00", "2024-02-29T23:59:59.000Z"),
        ("2016-12-31T23:59:60Z", "2016-12-31T23:59:60.000Z"),
    ] {
        assert_eq!(DATE_TIME.serialize(&json!(input)).unwrap(), serialized);
        assert_eq!(DATE_TIME.parse_value(&json!(input)).unwrap(), input, "keeps its precision");
        assert_eq!(parse_literal(&DATE_TIME, &format!("\"{input}\"")).unwrap(), input);
    }
    for input in [
        "2023-06-15",
        "2023-06-15T10:30:00",
        "2023-06-15T10:30Z",
        "2023-02-29T10:30:00Z",
        "2023-13-01T10:30:00Z",
        "2023-06-15T24:00:00Z",
        "2023-06-15T10:30:61Z",
        "2023-06-15T10:30:00.Z",
        "2023-06-15T10:30:00+01",
        "2023-06-15T10:30:00+0100",
        "2023-06-15T10:30:00-00:00",
        "2023-06-15T10:30:00Z ",
        "23-06-15T10:30:00Z",
        "",
        "é",
    ] {
        let message = format!("'{input}' is not a valid date and time with an offset, such as '2024-02-29T10:15:30Z'");
        assert_fails(DATE_TIME.serialize(&json!(input)), CoercionStage::Serialize, &message);
    }
    assert_fails(DATE_TIME.parse_value(&json!(1)), CoercionStage::ParseValue, "Expected a string, but it was a number");
    assert_fails(parse_literal(&DATE_TIME, "1"), CoercionStage::ParseLiteral, "a string, but it was an integer");
    assert_eq!(to_literal(&DATE_TIME, json!("2023-06-15T10:30:00Z")), r#""2023-06-15T10:30:00Z""#);
}

#[test]
fn dates() {
    for input in ["2023-06-15", "2024-02-29", "0001-01-01"] {
        assert_eq!(DATE.serialize(&json!(input)).unwrap(), input);
        assert_eq!(DATE.parse_value(&json!(input)).unwrap(), input);
        assert_eq!(parse_literal(&DATE, &format!("\"{input}\"")).unwrap(), input);
        assert_eq!(to_literal(&DATE, json!(input)), format!("\"{input}\""));
    }
    for input in [
        "2023-02-29",
        "2023-02-31",
        "2023-06-31",
        "2023-00-15",
        "2023-6-15",
        " 2023-6-15",
        "2023-06-15Z",
        "+12023-06-15",
        "-0001-06-15",
        "today",
    ] {
        let message = format!("'{input}' is not a valid date, such as '2024-02-29'");
        assert_fails(DATE.parse_value(&json!(input)), CoercionStage::ParseValue, &message);
    }
    assert_fails(DATE.parse_value(&json!(1)), CoercionStage::ParseValue, "Expected a string, but it was a number");
}

#[test]
fn times() {
    for (input, expected) in [
        ("10:30:00Z", "10:30:00Z"),
        ("10:30:15.120+02:00", "10:30:15.12+02:00"),
        ("00:00:00-18:00", "00:00:00-18:00"),
        ("10:30:00+00:00", "10:30:00Z"),
    ] {
        assert_eq!(TIME.serialize(&json!(input)).unwrap(), expected);
        assert_eq!(TIME.parse_value(&json!(input)).unwrap(), input);
    }
    for input in ["10:30:00", "10:30Z", "25:00:00Z", "10:30:00+02", "10:30:00+0200"] {
        let message = format!("'{input}' is not a valid time with an offset, such as '10:15:30Z'");
        assert_fails(TIME.serialize(&json!(input)), CoercionStage::Serialize, &message);
    }
}

// ---- Other numbers ----

#[test]
fn small_and_big_numbers() {
    assert_eq!(BYTE.parse_value(&json!("127")).unwrap(), 127);
    assert_fails(
        BYTE.parse_value(&json!(128)),
        CoercionStage::ParseValue,
        "converted to type 'Byte', but it was a number",
    );
    assert_fails(parse_literal(&SHORT, "32768"), CoercionStage::ParseLiteral, "in the Short range");
    assert_fails(parse_literal(&SHORT, r#""1""#), CoercionStage::ParseLiteral, "an integer, but it was a string");

    let big = "123456789012345678901234567890";
    assert_eq!(BIG_INTEGER.serialize(&json!(big)).unwrap(), number(big));
    assert_eq!(parse_literal(&BIG_INTEGER, big).unwrap(), number(big));
    assert_eq!(parse_literal(&BIG_INTEGER, "120.0").unwrap(), json!(120));
    assert_eq!(to_literal(&BIG_INTEGER, number(big)), big);
    assert_fails(parse_literal(&BIG_INTEGER, "1.5"), CoercionStage::ParseLiteral, "cannot be converted");
    let zeros = |count| number(&format!("1{}", "0".repeat(count)));
    assert_eq!(BIG_INTEGER.parse_value(&number("1e500")).unwrap(), zeros(500));
    assert_eq!(BIG_INTEGER.parse_value(&zeros(600)).unwrap(), zeros(600));
    assert_fails(
        BIG_INTEGER.parse_value(&number("1e501")),
        CoercionStage::ParseValue,
        "converted to type 'BigInteger'",
    );
    assert_fails(parse_literal(&BIG_INTEGER, "1e501"), CoercionStage::ParseLiteral, "cannot be converted");

    // The smallest exponent that fits in 64 bits.
    let smallest = "1e-9223372036854775808";
    assert_fails(parse_literal(&BIG_INTEGER, smallest), CoercionStage::ParseLiteral, "cannot be converted");

    let precise = "0.1234567890123456789012345678901234567890";
    assert_eq!(BIG_DECIMAL.parse_value(&json!(precise)).unwrap().to_string(), precise);
    assert_eq!(to_literal(&BIG_DECIMAL, number(precise)), precise);
    assert_eq!(BIG_DECIMAL.serialize(&json!("-.5")).unwrap().to_string(), "-0.5");
    assert_fails(BIG_DECIMAL.serialize(&json!("1.2.3")), CoercionStage::Serialize, "converted to type 'BigDecimal'");
}

// ---- Built-in scalars (graphql-java's own) ----

#[test]
fn int() {
    for input in [json!(42), json!(42.0), json!("42")] {
        assert_eq!(INT.serialize(&input).unwrap(), 42);
    }
    assert_fails(INT.serialize(&json!(2147483648i64)), CoercionStage::Serialize, "type 'Int', but it was a number");
    assert_eq!(INT.parse_value(&json!(42.0)).unwrap(), 42);
    assert_fails(INT.parse_value(&json!("42")), CoercionStage::ParseValue, "type 'Int', but it was a string");
    assert_fails(INT.parse_value(&json!(42.5)), CoercionStage::ParseValue, "type 'Int', but it was a number");
    assert_fails(INT.parse_value(&json!(2147483648i64)), CoercionStage::ParseValue, "integer range");
    assert_eq!(parse_literal(&INT, "-2147483648").unwrap(), i32::MIN);
    assert_fails(parse_literal(&INT, "2147483648"), CoercionStage::ParseLiteral, "integer range");
    assert_fails(parse_literal(&INT, "1.0"), CoercionStage::ParseLiteral, "an integer, but it was a decimal number");
}

#[test]
fn float() {
    assert_eq!(FLOAT.serialize(&json!("1.5")).unwrap(), json!(1.5));
    assert_eq!(FLOAT.parse_value(&json!(2)).unwrap(), json!(2.0));
    assert_fails(FLOAT.parse_value(&json!("1.5")), CoercionStage::ParseValue, "a number, but it was a string");
    assert_fails(FLOAT.serialize(&json!("NaN")), CoercionStage::Serialize, "type 'Float'");
    assert_fails(FLOAT.serialize(&json!("1e999")), CoercionStage::Serialize, "type 'Float'");
    assert_eq!(parse_literal(&FLOAT, "3").unwrap(), json!(3.0));
    assert_eq!(to_literal(&FLOAT, json!(3)), "3.0");
}

#[test]
fn string_boolean_and_id() {
    for (input, expected) in [
        (json!("x"), "x"),
        (json!(1), "1"),
        (json!(1.0), "1.0"),
        (json!(1e7), "10000000.0"),
        (json!(0.00012), "0.00012"),
        (json!(true), "true"),
        (json!(["a", 1]), r#"["a",1]"#),
        (json!({"a": 1, "b": null}), r#"{"a":1,"b":null}"#),
    ] {
        assert_eq!(STRING.serialize(&input).unwrap(), expected);
    }
    assert_fails(STRING.parse_value(&json!(1)), CoercionStage::ParseValue, "a string, but it was a number");

    for (input, expected) in [(json!("TRUE"), true), (json!(0), false), (json!(0.5), true)] {
        assert_eq!(BOOLEAN.serialize(&input).unwrap(), expected);
    }
    assert_fails(BOOLEAN.serialize(&json!("yes")), CoercionStage::Serialize, "type 'Boolean'");
    assert_fails(BOOLEAN.parse_value(&json!("true")), CoercionStage::ParseValue, "Expected a boolean");

    assert_eq!(ID.parse_value(&json!(7)).unwrap(), "7");
    assert_eq!(parse_literal(&ID, "7").unwrap(), "7");
    assert_fails(parse_literal(&ID, "true"), CoercionStage::ParseLiteral, "an integer or a string");
}

#[test]
fn backing_data_is_never_coerced() {
    let message = |operation: &str| format!("{operation} should not be called for BackingData scalar type");
    assert_fails(BACKING_DATA.serialize(&json!("any")), CoercionStage::Serialize, &message("serialize"));
    assert_fails(BACKING_DATA.parse_value(&json!("any")), CoercionStage::ParseValue, &message("parseValue"));
    assert_fails(parse_literal(&BACKING_DATA, r#""any""#), CoercionStage::ParseLiteral, &message("parseLiteral"));
}

/// Who asks `keeps` leaves out the conversion, so it must never be wrong about a value.
#[test]
fn a_kept_value_is_the_same_after_each_conversion() {
    let values = [
        json!("text"),
        json!(""),
        json!("7"),
        json!(true),
        json!(7),
        json!(-1),
        json!(i32::MAX),
        json!(i64::MAX),
        json!(1.0),
        json!(-0.0),
        json!(1e20),
        json!([1]),
        json!({"a": 1}),
        json!(null),
    ];
    let mut kept = 0;
    for scalar in [&INT, &FLOAT, &STRING, &BOOLEAN, &ID].iter().chain(&CORTENQL_STANDARD_SCALARS) {
        for value in values.iter().filter(|value| scalar.keeps(value)) {
            kept += 1;
            assert_eq!(value, &scalar.serialize(value).unwrap());
            assert_eq!(value, &scalar.parse_value(value).unwrap());
        }
    }
    // Three texts for String and ID, one Boolean and three numbers for Int.
    assert_eq!(10, kept);
}
