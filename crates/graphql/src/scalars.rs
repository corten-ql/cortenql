//! The scalars CortenQL supports and how their values are converted.
//!
//! Coerced values stay [`serde_json::Value`]s: `Date`, `DateTime` and
//! `Time` are checked strings, and numbers keep all their digits.
//!
//! Each scalar is a [`ScalarType`] static, found by name with [`scalar_type`]. `values_resolver` calls the
//! conversions when it coerces arguments and variables, and `temporal` parses the date and time formats.
//! Failures are [`CoercionError`]s, whose messages name values as GraphQL and JSON do.
use std::fmt;

use apollo_compiler::ast::{FloatValue, IntValue, Value};
use apollo_compiler::schema::EnumType;
use apollo_compiler::{Name, Node};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
use cortenql_errors::error::Error;
use cortenql_errors::errors_for_clients;
use serde_json::{Map, Number, Value as JsonValue};

use crate::temporal::{format_date_time, format_time, parse_date, parse_date_time, parse_time};

/// What was being done when a value did not fit its scalar type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoercionStage {
    /// Converting an internal value for a response, or to a literal.
    Serialize,
    /// Converting a value from outside the document, such as that of a variable.
    ParseValue,
    /// Converting a literal written in a document.
    ParseLiteral,
}

/// A value that does not fit its scalar or enum type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoercionError {
    /// Which conversion failed.
    pub stage: CoercionStage,
    /// What is wrong, for the client.
    pub message: String,
}
impl fmt::Display for CoercionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
errors_for_clients!(CoercionError);

/// An `Err` holding a [`CoercionError`].
fn fail<T>(stage: CoercionStage, message: String) -> Result<T, Error> {
    Err(CoercionError { stage, message }.into())
}

/// The conversion rules a [`ScalarType`] follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Int,
    Float,
    String,
    Boolean,
    Id,
    Date,
    DateTime,
    Time,
    Long,
    Short,
    Byte,
    BigInteger,
    BigDecimal,
    Json,
    BackingData,
}

/// A scalar type with its conversions between literals, external values, internal values and responses.
///
/// The only instances are the statics of this module; [`scalar_type`] finds one by name.
#[derive(Debug, PartialEq, Eq)]
pub struct ScalarType {
    /// The name of the scalar in a schema.
    pub name: &'static str,
    /// The description that the default schema gives the scalar.
    pub description: &'static str,
    /// Selects the conversion rules.
    kind: Kind,
}

/// Declares one `pub static` [`ScalarType`] per line, with any doc comment written above it.
macro_rules! scalars {
    ($($(#[$doc:meta])* $constant:ident = $name:literal, $kind:ident, $description:literal;)*) => {
        $($(#[$doc])*
        pub static $constant: ScalarType = ScalarType { name: $name, description: $description, kind: Kind::$kind };)*
    };
}
scalars! {
    /// `Int`: a signed 32-bit integer.
    INT = "Int", Int, "Built-in Int";
    /// `Float`: a double-precision number. Integer literals are accepted.
    FLOAT = "Float", Float, "Built-in Float";
    /// `String`.
    STRING = "String", String, "Built-in String";
    /// `Boolean`.
    BOOLEAN = "Boolean", Boolean, "Built-in Boolean";
    /// `ID`: a string internally. Integer literals and values are accepted and become their text.
    ID = "ID", Id, "Built-in ID";
    /// `Date`: a string of the form `yyyy-MM-dd`.
    DATE = "Date", Date, "An RFC-3339 compliant Full Date Scalar";
    /// `DateTime`: a string with date, time and offset. Responses always have three decimals of seconds.
    DATE_TIME = "DateTime", DateTime, "A slightly refined version of RFC-3339 compliant DateTime Scalar";
    /// `Time`: a string with a time of day and an offset.
    TIME = "Time", Time, "An RFC-3339 compliant Full Time Scalar";
    /// A number within CortenQL but a string in responses, since JavaScript loses precision above 2^53.
    LONG = "Long", Long, "Long type that serializes/deserializes to/from a string.";
    /// `Short`: a signed 16-bit integer.
    SHORT = "Short", Short, "A 16-bit signed integer";
    /// `Byte`: a signed 8-bit integer.
    BYTE = "Byte", Byte, "An 8-bit signed integer";
    /// `BigInteger`: a whole number of any size, given as a number or a string.
    BIG_INTEGER = "BigInteger", BigInteger, "An arbitrary precision signed integer";
    /// `BigDecimal`: a decimal number of any size, given as a number or a string.
    BIG_DECIMAL = "BigDecimal", BigDecimal, "An arbitrary precision signed decimal";
    /// `JSON`: any JSON value, passed through unchanged. A literal may contain variables.
    JSON = "JSON", Json, "A JSON scalar";
    /// For private fields, whose values are never coerced.
    BACKING_DATA = "BackingData", BackingData, "Custom scalar type for private fields";
}

/// The scalars supported by CortenQL, not including the built-in ones.
pub static CORTENQL_STANDARD_SCALARS: [&ScalarType; 10] =
    [&DATE, &BIG_DECIMAL, &BIG_INTEGER, &BYTE, &SHORT, &JSON, &TIME, &BACKING_DATA, &DATE_TIME, &LONG];

/// The scalars of the GraphQL specification.
static BUILT_IN_SCALARS: [&ScalarType; 5] = [&INT, &FLOAT, &STRING, &BOOLEAN, &ID];

/// The scalar with this name. Scalars that only a schema knows about accept any value, like `JSON`.
pub fn scalar_type(name: &str) -> &'static ScalarType {
    let known = BUILT_IN_SCALARS.iter().chain(&CORTENQL_STANDARD_SCALARS);
    known.copied().find(|scalar| scalar.name == name).unwrap_or(&JSON)
}

/// The internal value of an enum literal, which is the name of the enum value as a string.
///
/// Fails with a [`CoercionError`] at the `ParseLiteral` stage when `input` is not an enum literal or
/// names a value the enum does not have. graphql-java: `GraphQLEnumType.parseLiteral`.
pub fn parse_enum_literal(definition: &EnumType, input: &Value) -> Result<JsonValue, Error> {
    let stage = CoercionStage::ParseLiteral;
    let Value::Enum(value) = input else {
        return fail(stage, format!("Expected an enum value, but it was {}", kind_of_literal(input)));
    };
    if !definition.values.contains_key(value) {
        return fail(stage, format!("'{value}' is not a value of the enum '{}'", definition.name));
    }
    Ok(value.as_str().into())
}

/// The internal value of an enum value from outside, such as that of a variable. Not for null.
///
/// Fails with a [`CoercionError`] at the `ParseValue` stage when the enum has no value of that name.
/// graphql-java: `GraphQLEnumType.parseValue`.
pub fn parse_enum_value(definition: &EnumType, input: &JsonValue) -> Result<JsonValue, Error> {
    let value = value_text(input);
    if !definition.values.contains_key(value.as_str()) {
        let message = format!("'{value}' is not a value of the enum '{}'", definition.name);
        return fail(CoercionStage::ParseValue, message);
    }
    Ok(value.into())
}

impl ScalarType {
    /// Converts an internal value to the form it has in a response. Not for null.
    ///
    /// `String` and `ID` print whatever they get. Numbers and booleans are converted leniently, also from
    /// strings, and `Long` becomes a string. Dates and times are checked and written in their standard form.
    /// Fails with a [`CoercionError`] at the `Serialize` stage when the value does not fit, and always
    /// for `BackingData`.
    pub fn serialize(&self, input: &JsonValue) -> Result<JsonValue, Error> {
        let stage = CoercionStage::Serialize;
        match self.kind {
            Kind::String | Kind::Id => Ok(value_text(input).into()),
            Kind::Date => date(input, stage).map(|date| date.to_string().into()),
            Kind::DateTime => date_time(input, stage).map(|date_time| format_date_time(&date_time).into()),
            Kind::Time => time(input, stage).map(|(time, offset)| format_time(&time, &offset).into()),
            Kind::Long => self.convert(input, stage).map(|long| long.to_string().into()),
            Kind::BackingData => self.unsupported("serialize", stage),
            _ => self.convert(input, stage),
        }
    }

    /// Whether [`serialize`](Self::serialize) and [`parse_value`](Self::parse_value) are known to give back the same
    /// value, so that nobody has to call them. `false` if that is not known.
    pub fn keeps(&self, value: &JsonValue) -> bool {
        match self.kind {
            Kind::String | Kind::Id => value.is_string(),
            Kind::Boolean => value.is_boolean(),
            Kind::Int => value.as_i64().is_some_and(|value| i32::try_from(value).is_ok()),
            _ => false,
        }
    }

    /// Converts the value of a variable to its internal form. Not for null.
    ///
    /// The built-in scalars are strict about the JSON type: `Int` and `Float` need a number, `String` a string
    /// and `Boolean` a boolean. `ID` takes anything and makes it text. Fails with a [`CoercionError`] at
    /// the `ParseValue` stage when the value does not fit, and always for `BackingData`.
    pub fn parse_value(&self, input: &JsonValue) -> Result<JsonValue, Error> {
        let stage = CoercionStage::ParseValue;
        let expected = |what: &str| fail(stage, format!("Expected {what}, but it was {}", kind_of(input)));
        match self.kind {
            Kind::Int if !input.is_number() => self.mismatch(input, stage),
            Kind::Int => {
                let integer = number_text(input).and_then(|text| exact_integer(&text));
                let Some(integer) = integer else { return self.mismatch(input, stage) };
                match integer.parse::<i32>() {
                    Ok(value) => Ok(value.into()),
                    Err(_) => fail(stage, out_of_int_range(&integer)),
                }
            }
            Kind::Float if !input.is_number() => expected("a number"),
            Kind::String if !input.is_string() => expected("a string"),
            Kind::Boolean if !input.is_boolean() => expected("a boolean"),
            Kind::String => Ok(input.clone()),
            Kind::Id => Ok(value_text(input).into()),
            Kind::Date => date(input, stage).map(|date| date.to_string().into()),
            Kind::DateTime => date_time(input, stage).map(|_| input.clone()),
            Kind::Time => time(input, stage).map(|_| input.clone()),
            Kind::BackingData => self.unsupported("parseValue", stage),
            _ => self.convert(input, stage),
        }
    }

    /// Converts a literal in a document to its internal form. Only `JSON` may contain variables.
    ///
    /// `variables` is used for the variables inside a `JSON` literal, where an unset one becomes null. Fails
    /// with a [`CoercionError`] at the `ParseLiteral` stage when the literal is of the wrong kind or out
    /// of range, and always for `BackingData`.
    pub fn parse_literal(&self, input: &Value, variables: &Map<String, JsonValue>) -> Result<JsonValue, Error> {
        let stage = CoercionStage::ParseLiteral;
        let expected = |what: &str| fail(stage, format!("Expected {what}, but it was {}", kind_of_literal(input)));
        match (self.kind, input) {
            (Kind::Json, _) => Ok(json_literal(input, variables)),
            (Kind::BackingData, _) => self.unsupported("parseLiteral", stage),

            (Kind::Int, Value::Int(int)) => match int.as_str().parse::<i32>() {
                Ok(value) => Ok(value.into()),
                Err(_) => fail(stage, out_of_int_range(int.as_str())),
            },
            (Kind::Int, _) => expected("an integer"),
            (Kind::Float, Value::Int(_) | Value::Float(_)) => match input.to_f64().and_then(Number::from_f64) {
                Some(number) => Ok(number.into()),
                None => fail(stage, "Expected value to be in the Float range".to_owned()),
            },
            (Kind::Float, _) => expected("an integer or a decimal number"),
            (Kind::String | Kind::Id, Value::String(text)) => Ok(text.as_str().into()),
            (Kind::String, _) => expected("a string"),
            (Kind::Boolean, Value::Boolean(value)) => Ok((*value).into()),
            (Kind::Boolean, _) => expected("a boolean"),
            // An ID that is a number has no negative zero. `-0` is the only other
            // way to write an integer that the syntax allows.
            (Kind::Id, Value::Int(int)) => Ok(if int.as_str() == "-0" { "0" } else { int.as_str() }.into()),
            (Kind::Id, _) => expected("an integer or a string"),

            (Kind::Date | Kind::DateTime | Kind::Time, Value::String(text)) => {
                let text = JsonValue::from(text.as_str());
                match self.kind {
                    Kind::Date => date(&text, stage).map(|_| text),
                    Kind::DateTime => date_time(&text, stage).map(|_| text),
                    _ => time(&text, stage).map(|_| text),
                }
            }
            (Kind::Date | Kind::DateTime | Kind::Time, _) => expected("a string"),

            (Kind::Long, Value::String(text)) => match text.parse::<i64>() {
                Ok(value) => Ok(value.into()),
                Err(_) => fail(stage, format!("Expected value to be a Long but it was '{text}'")),
            },
            (Kind::Long | Kind::Short | Kind::Byte, Value::Int(int)) => {
                let (min, max) = self.integer_range();
                match int.as_str().parse::<i64>() {
                    Ok(value) if (min..=max).contains(&value) => Ok(value.into()),
                    _ => {
                        let range = self.name;
                        fail(stage, format!("Expected value to be in the {range} range but it was '{int}'"))
                    }
                }
            }
            (Kind::Long, _) => expected("an integer or a string"),
            (Kind::Short | Kind::Byte, _) => expected("an integer"),

            (Kind::BigInteger | Kind::BigDecimal, Value::String(_) | Value::Int(_) | Value::Float(_)) => {
                let text = match input {
                    Value::String(text) => text,
                    Value::Int(int) => int.as_str(),
                    Value::Float(float) => float.as_str(),
                    _ => unreachable!("matched above"),
                };
                let number = if self.kind == Kind::BigInteger { exact_integer(text) } else { decimal(text) };
                match number.and_then(|text| text.parse::<Number>().ok()) {
                    Some(number) => Ok(number.into()),
                    None => fail(stage, format!("'{text}' cannot be converted to type '{}'", self.name)),
                }
            }
            (Kind::BigInteger | Kind::BigDecimal, _) => expected("an integer, a decimal number or a string"),
        }
    }

    /// Converts an internal value to a literal. Not for null, except for `JSON`.
    ///
    /// Fails with a [`CoercionError`] at the `Serialize` stage when the value does not fit, and always
    /// for `BackingData`.
    pub fn value_to_literal(&self, input: &JsonValue) -> Result<Node<Value>, Error> {
        let stage = CoercionStage::Serialize;
        Ok(Node::new(match self.kind {
            // Upstream does not check the text of a DateTime here.
            Kind::String | Kind::Id | Kind::DateTime => Value::String(value_text(input)),
            Kind::Date | Kind::Time => Value::String(value_text(&self.serialize(input)?)),
            Kind::Json => return Ok(json_to_literal(input)),
            Kind::BackingData => return self.unsupported("valueToLiteral", stage),
            _ => match self.convert(input, stage)? {
                JsonValue::Bool(value) => Value::Boolean(value),
                number => {
                    let text = number.to_string();
                    // The digits of a BigDecimal are part of its value: 5 and 5.0 are different arguments.
                    let is_whole = self.kind == Kind::BigDecimal && !text.contains(['.', 'e', 'E']);
                    if matches!(self.kind, Kind::Float | Kind::BigDecimal) && !is_whole {
                        float_literal(&text)
                    } else {
                        Value::Int(IntValue::new_parsed(&text))
                    }
                }
            },
        }))
    }

    /// The lenient conversion of numbers and booleans, which also accepts strings.
    fn convert(&self, input: &JsonValue, stage: CoercionStage) -> Result<JsonValue, Error> {
        let text = number_text(input);
        let converted: Option<JsonValue> = match self.kind {
            Kind::Boolean => match input {
                JsonValue::Bool(value) => Some((*value).into()),
                JsonValue::String(text) => match text.to_lowercase().as_str() {
                    "true" => Some(true.into()),
                    "false" => Some(false.into()),
                    _ => None,
                },
                _ => text.map(|text| is_nonzero(&text).into()),
            },
            Kind::Int | Kind::Long | Kind::Short | Kind::Byte => {
                let (min, max) = self.integer_range();
                let value = text.and_then(|text| exact_integer(&text)?.parse::<i64>().ok());
                value.filter(|value| (min..=max).contains(value)).map(JsonValue::from)
            }
            Kind::Float => {
                let value = text.and_then(|text| decimal(&text)?.parse::<f64>().ok());
                value.and_then(Number::from_f64).map(JsonValue::from)
            }
            Kind::BigInteger => text.and_then(|text| parse_number(&exact_integer(&text)?)),
            Kind::BigDecimal => text.and_then(|text| parse_number(&decimal(&text)?)),
            _ => Some(input.clone()),
        };
        converted.map_or_else(|| self.mismatch(input, stage), Ok)
    }

    /// The smallest and largest value of an integer scalar. Other kinds get the range of `Long`.
    fn integer_range(&self) -> (i64, i64) {
        match self.kind {
            Kind::Byte => (i8::MIN.into(), i8::MAX.into()),
            Kind::Short => (i16::MIN.into(), i16::MAX.into()),
            Kind::Int => (i32::MIN.into(), i32::MAX.into()),
            _ => (i64::MIN, i64::MAX),
        }
    }

    /// The error for an input that cannot be converted to this scalar.
    fn mismatch<T>(&self, input: &JsonValue, stage: CoercionStage) -> Result<T, Error> {
        let (name, actual) = (self.name, kind_of(input));
        fail(stage, format!("Expected a value that can be converted to type '{name}', but it was {actual}"))
    }

    /// The error for a conversion that `BackingData` does not have.
    fn unsupported<T>(&self, operation: &str, stage: CoercionStage) -> Result<T, Error> {
        let name = self.name;
        fail(stage, format!("{operation} should not be called for {name} scalar type. This is a no-op."))
    }
}

/// The message for an integer that does not fit in 32 bits.
fn out_of_int_range(value: &str) -> String {
    format!("Expected value to be in the integer range, but it was a '{value}'")
}

// ---- JSON ----

/// The JSON value of a literal for the `JSON` scalar. Enum values become strings and unset variables null.
fn json_literal(input: &Value, variables: &Map<String, JsonValue>) -> JsonValue {
    match input {
        Value::Null => JsonValue::Null,
        Value::Enum(name) => name.as_str().into(),
        Value::Variable(name) => variables.get(name.as_str()).cloned().unwrap_or_default(),
        Value::String(text) => text.as_str().into(),
        Value::Float(number) => parse_number(number.as_str()).unwrap_or_default(),
        Value::Int(number) => parse_number(number.as_str()).unwrap_or_default(),
        Value::Boolean(value) => (*value).into(),
        Value::List(values) => values.iter().map(|value| json_literal(value, variables)).collect(),
        Value::Object(fields) => {
            fields.iter().map(|(name, value)| (json_key(name), json_literal(value, variables))).collect()
        }
    }
}

/// The literal for a JSON value. Numbers with a point or exponent become float literals.
fn json_to_literal(input: &JsonValue) -> Node<Value> {
    Node::new(match input {
        JsonValue::Null => Value::Null,
        JsonValue::Bool(value) => Value::Boolean(*value),
        JsonValue::String(text) => Value::String(text.clone()),
        JsonValue::Number(number) => {
            let text = number.to_string();
            if text.contains(['.', 'e', 'E']) {
                float_literal(&text)
            } else {
                Value::Int(IntValue::new_parsed(&text))
            }
        }
        JsonValue::Array(values) => Value::List(values.iter().map(json_to_literal).collect()),
        JsonValue::Object(fields) => {
            Value::Object(fields.iter().map(|(key, value)| (key_name(key), json_to_literal(value))).collect())
        }
    })
}

/// The name for a key of a JSON object. As upstream, any key is allowed, also one that is not a GraphQL name.
///
/// That one gets quotes, as in JSON. Literals are printed, for example to find a plan in the cache. A key without quotes
/// could contain syntax that looks like other arguments and fields.
fn key_name(key: &str) -> Name {
    Name::new(key).unwrap_or_else(|_| Name::new_unchecked(&JsonValue::from(key).to_string()))
}
/// The key that [`key_name`] made this name for.
fn json_key(name: &Name) -> String {
    let quoted = name.starts_with('"').then(|| serde_json::from_str(name).ok()).flatten();
    quoted.unwrap_or_else(|| name.to_string())
}

// ---- Numbers ----

/// `text` as a JSON number, if it is one.
fn parse_number(text: &str) -> Option<JsonValue> {
    text.parse::<Number>().ok().map(JsonValue::from)
}

/// A float literal for `text`, with `.0` appended when it has neither a point nor an exponent.
fn float_literal(text: &str) -> Value {
    let suffix = if text.contains(['.', 'e', 'E']) { "" } else { ".0" };
    Value::Float(FloatValue::new_parsed(&format!("{text}{suffix}")))
}

/// The text of a number, or of a string that may have one. `None` for other values.
fn number_text(input: &JsonValue) -> Option<String> {
    match input {
        JsonValue::Number(number) => Some(number.to_string()),
        JsonValue::String(text) => Some(text.clone()),
        _ => None,
    }
}

/// The parts of a decimal number as written: `[sign]integer[.fraction][e exponent]`.
struct Decimal<'a> {
    negative: bool,
    integer: &'a str,
    fraction: &'a str,
    exponent: i32,
}

impl<'a> Decimal<'a> {
    /// Reads `text`, such as `-1.50e3`. Digits can be missing on one side of the point.
    fn parse(text: &'a str) -> Option<Self> {
        let is_digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
        let (negative, unsigned) = match text.as_bytes().first()? {
            b'-' => (true, &text[1..]),
            b'+' => (false, &text[1..]),
            _ => (false, text),
        };
        let (number, exponent) = match unsigned.split_once(['e', 'E']) {
            Some((number, exponent)) => (number, exponent.parse().ok()?),
            None => (unsigned, 0),
        };
        let (integer, fraction) = number.split_once('.').unwrap_or((number, ""));
        let valid = is_digits(integer) && is_digits(fraction) && !(integer.is_empty() && fraction.is_empty());
        valid.then_some(Self { negative, integer, fraction, exponent })
    }
}

/// Whether `text` is a decimal number other than zero.
fn is_nonzero(text: &str) -> bool {
    let has_nonzero_digit = |digits: &str| digits.bytes().any(|digit| digit != b'0');
    Decimal::parse(text).is_some_and(|d| has_nonzero_digit(d.integer) || has_nonzero_digit(d.fraction))
}

/// Rewrites a decimal with the digits it has, in the form JSON requires.
fn decimal(text: &str) -> Option<String> {
    let Decimal { negative, integer, fraction, exponent } = Decimal::parse(text)?;
    let sign = if negative && is_nonzero(text) { "-" } else { "" };
    let integer = integer.trim_start_matches('0');
    let integer = if integer.is_empty() { "0" } else { integer };
    let point = if fraction.is_empty() { "" } else { "." };
    let exponent = if exponent == 0 { String::new() } else { format!("e{exponent}") };
    Some(format!("{sign}{integer}{point}{fraction}{exponent}"))
}

/// The digits of a decimal that is a whole number. An exponent can add at most 500 zeros. With more, a
/// list of short numbers like `1e10000` would fill the memory.
fn exact_integer(text: &str) -> Option<String> {
    const MAX_ZEROS: usize = 500;
    let Decimal { negative, integer, fraction, exponent } = Decimal::parse(text)?;
    let digits = format!("{integer}{fraction}");
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        return Some("0".to_owned());
    }
    // The value is `significant` times ten to the power of `zeros`.
    let zeros = exponent as i64 + integer.len() as i64 - significant.len() as i64;
    let zeros = usize::try_from(zeros).ok().filter(|zeros| significant.len() + zeros <= digits.len() + MAX_ZEROS)?;
    let sign = if negative { "-" } else { "" };
    Some(format!("{sign}{}{}", significant.trim_start_matches('0'), "0".repeat(zeros)))
}

// ---- Dates and times ----

/// The date in a string value, or the error of the `Date` scalar.
fn date(input: &JsonValue, stage: CoercionStage) -> Result<NaiveDate, Error> {
    let text = text_of(input, stage)?;
    parse_date(text).map_or_else(|| wrong_form(stage, text, "date", "2024-02-29"), Ok)
}

/// The time in a string value, or the error of the `Time` scalar.
fn time(input: &JsonValue, stage: CoercionStage) -> Result<(NaiveTime, FixedOffset), Error> {
    let text = text_of(input, stage)?;
    parse_time(text).map_or_else(|| wrong_form(stage, text, "time with an offset", "10:15:30Z"), Ok)
}

/// The date and time in a string value, or the error of the `DateTime` scalar. An offset of `-00:00` is refused,
/// because it says that the offset is not known.
fn date_time(input: &JsonValue, stage: CoercionStage) -> Result<DateTime<FixedOffset>, Error> {
    let text = text_of(input, stage)?;
    let date_time = parse_date_time(text).filter(|_| !text.ends_with("-00:00"));
    date_time.map_or_else(|| wrong_form(stage, text, "date and time with an offset", "2024-02-29T10:15:30Z"), Ok)
}

/// The text of a date or time, or the error for another kind of value.
fn text_of(input: &JsonValue, stage: CoercionStage) -> Result<&str, Error> {
    match input {
        JsonValue::String(text) => Ok(text),
        _ => fail(stage, format!("Expected a string, but it was {}", kind_of(input))),
    }
}

/// The error for a text that is not a date or time, or that is written in another way than `example`.
fn wrong_form<T>(stage: CoercionStage, text: &str, what: &str, example: &str) -> Result<T, Error> {
    fail(stage, format!("'{text}' is not a valid {what}, such as '{example}'"))
}

// ---- Names and texts of values ----

/// What kind of JSON value this is, for messages.
pub(crate) fn kind_of(input: &JsonValue) -> &'static str {
    match input {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "a boolean",
        JsonValue::String(_) => "a string",
        JsonValue::Number(_) => "a number",
        JsonValue::Array(_) => "a list",
        JsonValue::Object(_) => "an object",
    }
}

/// What kind of literal this is, for messages.
fn kind_of_literal(input: &Value) -> &'static str {
    match input {
        Value::Null => "null",
        Value::Enum(_) => "an enum value",
        Value::Variable(_) => "a variable",
        Value::String(_) => "a string",
        Value::Float(_) => "a decimal number",
        Value::Int(_) => "an integer",
        Value::Boolean(_) => "a boolean",
        Value::List(_) => "a list",
        Value::Object(_) => "an object",
    }
}

/// The text of a value as the `String` and `ID` scalars give it: a string as it is, and anything else as JSON.
pub fn value_text(input: &JsonValue) -> String {
    match input {
        JsonValue::String(text) => text.clone(),
        _ => input.to_string(),
    }
}

/// A literal as it is written in a document, on one line.
pub(crate) fn literal_text(value: &Value) -> String {
    value.serialize().no_indent().to_string()
}
