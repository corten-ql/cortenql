//! The scalars CortenQL supports and how their values are converted.
//!
//! Kotlin coerces to Java objects. Here coerced values stay [`serde_json::Value`]s: `Date`, `DateTime` and
//! `Time` are checked strings, and numbers keep all their digits.
//!
//! Each scalar is a [`ScalarType`] static, found by name with [`scalar_type`]. `values_resolver` calls the
//! conversions when it coerces arguments and variables, and `temporal` parses the date and time formats.
//! Failures are [`CoercingException`]s whose messages follow graphql-java.
use std::fmt;

use apollo_compiler::ast::{FloatValue, IntValue, Value};
use apollo_compiler::schema::EnumType;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, Throwable};
use serde_json::{Map, Number, Value as JsonValue};

use crate::temporal::{format_date_time, parse_date_time, Date, OffsetTime};

/// What was being done when a value did not fit its scalar type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoercionStage {
    /// Converting an internal value for a response, or to a literal.
    /// graphql-java: `CoercingSerializeException`.
    Serialize,
    /// Converting a value from outside the document, such as that of a variable.
    /// graphql-java: `CoercingParseValueException`.
    ParseValue,
    /// Converting a literal written in a document.
    /// graphql-java: `CoercingParseLiteralException`.
    ParseLiteral,
}

/// A value that does not fit its scalar or enum type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoercingException {
    /// Which conversion failed.
    pub stage: CoercionStage,
    /// The message, worded as graphql-java words it.
    pub message: String,
}
impl fmt::Display for CoercingException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for CoercingException {}
impl CortenQLException for CoercingException {}

/// An `Err` holding a [`CoercingException`].
fn fail<T>(stage: CoercionStage, message: String) -> Result<T, Throwable> {
    Err(CoercingException { stage, message }.into())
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
/// Fails with a [`CoercingException`] at the `ParseLiteral` stage when `input` is not an enum literal or
/// names a value the enum does not have. graphql-java: `GraphQLEnumType.parseLiteral`.
pub fn parse_enum_literal(definition: &EnumType, input: &Value) -> Result<JsonValue, Throwable> {
    let stage = CoercionStage::ParseLiteral;
    let Value::Enum(value) = input else {
        let actual = ast_type_name(input);
        return fail(stage, format!("Expected an AST type of 'EnumValue' but it was a '{actual}'"));
    };
    if !definition.values.contains_key(value) {
        let name = &definition.name;
        return fail(
            stage,
            format!("Literal value not in allowable values for enum '{name}' - '{}'", literal_text(input)),
        );
    }
    Ok(value.as_str().into())
}

/// The internal value of an enum value from outside, such as that of a variable. Not for null.
///
/// The input is taken as text, so a number or boolean is looked up by how it prints. Fails with a
/// [`CoercingException`] at the `ParseValue` stage when the enum has no value of that name.
/// graphql-java: `GraphQLEnumType.parseValue`.
pub fn parse_enum_value(definition: &EnumType, input: &JsonValue) -> Result<JsonValue, Throwable> {
    let value = java_string(input);
    if !definition.values.contains_key(value.as_str()) {
        let message = format!("Invalid input for enum '{}'. No value found for name '{value}'", definition.name);
        return fail(CoercionStage::ParseValue, message);
    }
    Ok(value.into())
}

impl ScalarType {
    /// Converts an internal value to the form it has in a response. Not for null.
    ///
    /// `String` and `ID` print whatever they get. Numbers and booleans are converted leniently, also from
    /// strings, and `Long` becomes a string. Dates and times are checked and written in their standard form.
    /// Fails with a [`CoercingException`] at the `Serialize` stage when the value does not fit, and always
    /// for `BackingData`.
    pub fn serialize(&self, input: &JsonValue) -> Result<JsonValue, Throwable> {
        let stage = CoercionStage::Serialize;
        match self.kind {
            Kind::String | Kind::Id => Ok(java_string(input).into()),
            Kind::Date => date(input, stage).map(|date| date.format().into()),
            Kind::DateTime => date_time(input, stage).map(|(date, time)| format_date_time(&date, &time).into()),
            Kind::Time => time(input, stage).map(|time| time.format().into()),
            Kind::Long => self.convert(input, stage).map(|long| long.to_string().into()),
            Kind::BackingData => self.unsupported("serialize", stage),
            _ => self.convert(input, stage),
        }
    }

    /// Converts the value of a variable to its internal form. Not for null.
    ///
    /// The built-in scalars are strict about the JSON type: `Int` and `Float` need a number, `String` a string
    /// and `Boolean` a boolean. `ID` takes anything and makes it text. Fails with a [`CoercingException`] at
    /// the `ParseValue` stage when the value does not fit, and always for `BackingData`.
    pub fn parse_value(&self, input: &JsonValue) -> Result<JsonValue, Throwable> {
        let stage = CoercionStage::ParseValue;
        let expected =
            |what: &str| fail(stage, format!("Expected a {what} input, but it was a '{}'", type_name(input)));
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
            Kind::Float if !input.is_number() => expected("Number"),
            Kind::String if !input.is_string() => expected("String"),
            Kind::Boolean if !input.is_boolean() => expected("Boolean"),
            Kind::String => Ok(input.clone()),
            Kind::Id => Ok(java_string(input).into()),
            Kind::Date => date(input, stage).map(|date| date.format().into()),
            Kind::DateTime => date_time(input, stage).map(|_| input.clone()),
            Kind::Time => time(input, stage).map(|_| input.clone()),
            Kind::BackingData => self.unsupported("parseValue", stage),
            _ => self.convert(input, stage),
        }
    }

    /// Old versions of graphql-java accepted more than [`parse_value`](Self::parse_value) does, such as `"true"`
    /// for a boolean. This converts such values to ones that are accepted, and leaves all others alone.
    /// graphql-java: `LegacyCoercingInputInterceptor.migratesValues`.
    pub fn migrate_legacy_value(&self, input: &JsonValue) -> JsonValue {
        let migrated = match (self.kind, input) {
            (Kind::Boolean, JsonValue::String(text)) => match text.to_lowercase().as_str() {
                "true" => Some(true.into()),
                "false" => Some(false.into()),
                _ => None,
            },
            (Kind::Boolean, JsonValue::Number(number)) => Some(is_nonzero(&number.to_string()).into()),
            (Kind::Float, JsonValue::String(text)) => {
                let double = decimal(text).and_then(|text| text.parse().ok()).and_then(Number::from_f64);
                double.map(JsonValue::Number)
            }
            (Kind::Int, JsonValue::String(text)) => {
                let integer = exact_integer(text).and_then(|text| text.parse::<i32>().ok());
                integer.map(JsonValue::from)
            }
            (Kind::String, _) => Some(java_string(input).into()),
            _ => None,
        };
        migrated.unwrap_or_else(|| input.clone())
    }

    /// Converts a literal in a document to its internal form. Only `JSON` may contain variables.
    ///
    /// `variables` is used for the variables inside a `JSON` literal, where an unset one becomes null. Fails
    /// with a [`CoercingException`] at the `ParseLiteral` stage when the literal is of the wrong kind or out
    /// of range, and always for `BackingData`.
    pub fn parse_literal(&self, input: &Value, variables: &Map<String, JsonValue>) -> Result<JsonValue, Throwable> {
        let stage = CoercionStage::ParseLiteral;
        let actual = ast_type_name(input);
        let expected = |what: &str| fail(stage, format!("Expected AST type {what} but was '{actual}'."));
        let built_in = |what: &str| fail(stage, format!("Expected an AST type of {what} but it was a '{actual}'"));
        match (self.kind, input) {
            (Kind::Json, _) => Ok(json_literal(input, variables)),
            (Kind::BackingData, _) => self.unsupported("parseLiteral", stage),

            (Kind::Int, Value::Int(int)) => match int.as_str().parse::<i32>() {
                Ok(value) => Ok(value.into()),
                Err(_) => fail(stage, out_of_int_range(int.as_str())),
            },
            (Kind::Int, _) => built_in("'IntValue'"),
            (Kind::Float, Value::Int(_) | Value::Float(_)) => match input.to_f64().and_then(Number::from_f64) {
                Some(number) => Ok(number.into()),
                None => fail(stage, "Expected value to be in the Float range".to_owned()),
            },
            (Kind::Float, _) => built_in("'IntValue' or 'FloatValue'"),
            (Kind::String | Kind::Id, Value::String(text)) => Ok(text.as_str().into()),
            (Kind::String, _) => built_in("'StringValue'"),
            (Kind::Boolean, Value::Boolean(value)) => Ok((*value).into()),
            (Kind::Boolean, _) => built_in("'BooleanValue'"),
            // graphql-java keeps the integer as a `BigInteger`, which has no negative zero. `-0` is the only other
            // way to write an integer that the syntax allows.
            (Kind::Id, Value::Int(int)) => Ok(if int.as_str() == "-0" { "0" } else { int.as_str() }.into()),
            (Kind::Id, _) => built_in("'IntValue' or 'StringValue'"),

            (Kind::Date | Kind::DateTime | Kind::Time, Value::String(text)) => {
                let text = JsonValue::from(text.as_str());
                match self.kind {
                    Kind::Date => date(&text, stage).map(|date| date.format().into()),
                    Kind::DateTime => date_time(&text, stage).map(|_| text),
                    _ => time(&text, stage).map(|_| text),
                }
            }
            (Kind::Date | Kind::DateTime | Kind::Time, _) => expected("'StringValue'"),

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
            (Kind::Long, _) => expected("'IntValue' or 'StringValue'"),
            (Kind::Short | Kind::Byte, _) => expected("'IntValue'"),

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
                    None => fail(
                        stage,
                        format!("Unable to turn AST input into a '{}' : '{}'", self.name, literal_text(input)),
                    ),
                }
            }
            (Kind::BigInteger | Kind::BigDecimal, _) => expected("'IntValue', 'StringValue' or 'FloatValue'"),
        }
    }

    /// Converts an internal value to a literal. Not for null, except for `JSON`.
    ///
    /// Fails with a [`CoercingException`] at the `Serialize` stage when the value does not fit, and always
    /// for `BackingData`.
    pub fn value_to_literal(&self, input: &JsonValue) -> Result<Node<Value>, Throwable> {
        let stage = CoercionStage::Serialize;
        Ok(Node::new(match self.kind {
            // Upstream does not check the text of a DateTime here.
            Kind::String | Kind::Id | Kind::DateTime => Value::String(java_string(input)),
            Kind::Date | Kind::Time => Value::String(java_string(&self.serialize(input)?)),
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
    fn convert(&self, input: &JsonValue, stage: CoercionStage) -> Result<JsonValue, Throwable> {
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

    /// The error for an input of the wrong type, worded differently for built-in and CortenQL scalars.
    fn mismatch<T>(&self, input: &JsonValue, stage: CoercionStage) -> Result<T, Throwable> {
        let (name, actual) = (self.name, type_name(input));
        fail(
            stage,
            if BUILT_IN_SCALARS.contains(&self) {
                format!("Expected a value that can be converted to type '{name}' but it was a '{actual}'")
            } else {
                format!("Expected type '{name}' but was '{actual}'.")
            },
        )
    }

    /// The error for a conversion that `BackingData` does not have.
    fn unsupported<T>(&self, operation: &str, stage: CoercionStage) -> Result<T, Throwable> {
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
            fields.iter().map(|(name, value)| (name.to_string(), json_literal(value, variables))).collect()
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
        // As upstream, any key is allowed, even one that could not be written in a document.
        JsonValue::Object(fields) => Value::Object(
            fields.iter().map(|(key, value)| (Name::new_unchecked(key), json_to_literal(value))).collect(),
        ),
    })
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

/// What Java would pass to `BigDecimal(input.toString())`.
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
    /// Accepts what `java.math.BigDecimal(String)` does.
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

/// The digits of a decimal that is a whole number. Gives up on absurdly long ones.
fn exact_integer(text: &str) -> Option<String> {
    const MAX_ZEROS: usize = 10_000;
    let Decimal { negative, integer, fraction, exponent } = Decimal::parse(text)?;
    let digits = format!("{integer}{fraction}");
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        return Some("0".to_owned());
    }
    // The value is `significant` times ten to the power of `zeros`.
    let zeros = exponent as i64 + integer.len() as i64 - significant.len() as i64;
    let zeros = usize::try_from(zeros).ok().filter(|zeros| *zeros <= MAX_ZEROS)?;
    let sign = if negative { "-" } else { "" };
    Some(format!("{sign}{}{}", significant.trim_start_matches('0'), "0".repeat(zeros)))
}

// ---- Dates and times ----

/// The date in a string value, or the error of the `Date` scalar.
fn date(input: &JsonValue, stage: CoercionStage) -> Result<Date, Throwable> {
    let Some(text) = input.as_str() else { return not_temporal(input, stage) };
    Date::parse(text).or_else(|detail| invalid("RFC3339 full date", text, &detail, stage))
}

/// The time in a string value, or the error of the `Time` scalar.
fn time(input: &JsonValue, stage: CoercionStage) -> Result<OffsetTime, Throwable> {
    let Some(text) = input.as_str() else { return not_temporal(input, stage) };
    OffsetTime::parse(text).or_else(|detail| invalid("RFC3339 full time", text, &detail, stage))
}

/// The date and time in a string value, or the error of the `DateTime` scalar. An offset of `-00:00` is
/// rejected.
fn date_time(input: &JsonValue, stage: CoercionStage) -> Result<(Date, OffsetTime), Throwable> {
    let Some(text) = input.as_str() else {
        let actual = type_name(input);
        return fail(
            stage,
            if stage == CoercionStage::Serialize {
                format!("Expected something we can convert to 'java.time.OffsetDateTime' but was '{actual}'.")
            } else {
                format!("Expected a 'String' but was '{actual}'.")
            },
        );
    };
    match parse_date_time(text) {
        Ok(_) if text.ends_with("-00:00") => {
            fail(stage, format!("Invalid value : '{text}'. Negative zero offset is not allowed"))
        }
        Ok(parsed) => Ok(parsed),
        Err(detail) => invalid("RFC3339", text, &detail, stage),
    }
}

/// The error for a `Date` or `Time` value that is not a string.
fn not_temporal<T>(input: &JsonValue, stage: CoercionStage) -> Result<T, Throwable> {
    let actual = type_name(input);
    fail(stage, format!("Expected a 'String' or 'java.time.temporal.TemporalAccessor' but was '{actual}'."))
}

/// The error for text that is not in the expected date or time format. `detail` says where it is wrong.
fn invalid<T>(what: &str, text: &str, detail: &str, stage: CoercionStage) -> Result<T, Throwable> {
    fail(stage, format!("Invalid {what} value : '{text}'. because of : 'Text '{text}' could not be parsed{detail}'"))
}

// ---- Java names and strings ----

/// The simple name of the Java class this value would have.
pub(crate) fn type_name(input: &JsonValue) -> &'static str {
    match input {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "Boolean",
        JsonValue::String(_) => "String",
        JsonValue::Array(_) => "ArrayList",
        JsonValue::Object(_) => "LinkedHashMap",
        JsonValue::Number(number) => {
            let text = number.to_string();
            if text.contains(['.', 'e', 'E']) {
                "Double"
            } else if text.parse::<i32>().is_ok() {
                "Integer"
            } else if text.parse::<i64>().is_ok() {
                "Long"
            } else {
                "BigInteger"
            }
        }
    }
}

/// The name graphql-java has for this kind of literal, for messages.
fn ast_type_name(input: &Value) -> &'static str {
    match input {
        Value::Null => "NullValue",
        Value::Enum(_) => "EnumValue",
        Value::Variable(_) => "VariableReference",
        Value::String(_) => "StringValue",
        Value::Float(_) => "FloatValue",
        Value::Int(_) => "IntValue",
        Value::Boolean(_) => "BooleanValue",
        Value::List(_) => "ArrayValue",
        Value::Object(_) => "ObjectValue",
    }
}

/// The text of a value as error messages and the `String` and `ID` scalars show it.
///
/// Strings are not quoted, lists print as `[a, b]`, objects as `{key=value}`, and very small or large
/// doubles in the form `1.0E7`. This is what Java's `toString()` gives for the same value.
pub fn java_string(input: &JsonValue) -> String {
    let join = |parts: Vec<String>| parts.join(", ");
    match input {
        JsonValue::String(text) => text.clone(),
        JsonValue::Number(number) => java_number(&number.to_string()),
        JsonValue::Array(values) => format!("[{}]", join(values.iter().map(java_string).collect())),
        JsonValue::Object(fields) => {
            format!("{{{}}}", join(fields.iter().map(|(k, v)| format!("{k}={}", java_string(v))).collect()))
        }
        _ => input.to_string(),
    }
}

/// Doubles below 0.001 and from ten million up are written as `1.0E7`. Other numbers are unchanged.
fn java_number(text: &str) -> String {
    let Some(double) = text.parse::<f64>().ok().filter(|_| text.contains(['.', 'e', 'E'])) else {
        return text.to_owned();
    };
    let is_double = Number::from_f64(double).is_some_and(|number| number.to_string() == text);
    if !is_double || double == 0.0 || (1e-3..1e7).contains(&double.abs()) {
        return text.to_owned();
    }
    let scientific = format!("{double:e}");
    let (digits, exponent) = scientific.split_once('e').expect("formatted with an exponent");
    let point = if digits.contains('.') { "" } else { ".0" };
    format!("{digits}{point}E{exponent}")
}

/// The text of a float literal as Java's `BigDecimal.toString` prints it, which graphql-java's `FloatValue` holds:
/// `1e-2` becomes `0.01`, and `1e-400` becomes `1E-400`.
fn java_big_decimal(text: &str) -> String {
    let (negative, text) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let Ok(exponent) = exponent.parse::<i64>() else { return text.to_owned() };
    let digits = format!("{integer}{fraction}");
    let digits = match digits.trim_start_matches('0') {
        "" => "0",
        digits => digits,
    };
    let scale = fraction.len() as i64 - exponent;
    let adjusted = digits.len() as i64 - 1 - scale;
    let body = if scale >= 0 && adjusted >= -6 {
        let scale = scale as usize;
        if scale == 0 {
            digits.to_owned()
        } else if digits.len() > scale {
            format!("{}.{}", &digits[..digits.len() - scale], &digits[digits.len() - scale..])
        } else {
            format!("0.{}{digits}", "0".repeat(scale - digits.len()))
        }
    } else {
        let (first, rest) = digits.split_at(1);
        let point = if rest.is_empty() { String::new() } else { format!(".{rest}") };
        let sign = if adjusted > 0 { "+" } else { "" };
        let exponent = if adjusted == 0 { String::new() } else { format!("E{sign}{adjusted}") };
        format!("{first}{point}{exponent}")
    };
    if negative && digits != "0" {
        format!("-{body}")
    } else {
        body
    }
}

/// A literal as it appears in the messages of graphql-java.
pub(crate) fn literal_text(value: &Value) -> String {
    match value {
        Value::Null => "NullValue{}".into(),
        Value::Enum(name) => format!("EnumValue{{name='{name}'}}"),
        Value::Variable(name) => format!("VariableReference{{name='{name}'}}"),
        Value::String(text) => format!("StringValue{{value='{text}'}}"),
        Value::Int(int) => format!("IntValue{{value={int}}}"),
        Value::Float(float) => format!("FloatValue{{value={}}}", java_big_decimal(float.as_str())),
        Value::Boolean(value) => format!("BooleanValue{{value={value}}}"),
        Value::List(items) => {
            let items: Vec<String> = items.iter().map(|item| literal_text(item)).collect();
            format!("ArrayValue{{values=[{}]}}", items.join(", "))
        }
        Value::Object(fields) => {
            let field = |(name, value): &(Name, Node<Value>)| {
                format!("ObjectField{{name='{name}', value={}}}", literal_text(value))
            };
            let fields: Vec<String> = fields.iter().map(field).collect();
            format!("ObjectValue{{objectFields=[{}]}}", fields.join(", "))
        }
    }
}
