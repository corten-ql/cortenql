//! What the scalars accept and give: those of the specification, and those that CortenQL adds.
//!
//! The specification leaves room for the conversion of results and does not know the other scalars. There the
//! rules are those of graphql-java, which upstream uses. `golden/` of `cortenql_conformance` has what graphql-java
//! does with several thousand inputs, and a test compares this module with it.
//!
//! The golden file is also why the conversions are more lenient than one would expect.
//!
//! All numbers are exact, so `Float` is the only one that rounds.
use serde_json::{Map, Number, Value as JsonValue};

use crate::case::{InputValue, JsonMap};

/// The scalars of the specification.
pub const BUILT_IN: &[&str] = &["Int", "Float", "String", "ID", "Boolean"];
/// The scalars that CortenQL adds to every schema. `BackingData` is not one for clients.
pub const CORTENQL: &[&str] =
    &["Long", "Short", "Byte", "BigInteger", "BigDecimal", "Date", "DateTime", "Time", "JSON"];
/// Whether there is a scalar with this name.
pub fn is_scalar(name: &str) -> bool {
    BUILT_IN.contains(&name) || CORTENQL.contains(&name)
}

/// The value that a resolver gets for what a client sent for a variable. `None` if it does not fit.
///
/// The scalars of the specification only take their own kind of JSON, except that an `ID` can be anything. The others
/// also take numbers that are written as text. A `DateTime` keeps its microseconds, as the Kotlin engine showed.
pub fn from_variable(scalar: &str, value: &JsonValue) -> Option<JsonValue> {
    match (scalar, value) {
        ("ID", _) => Some(java_text(value).into()),
        ("String", JsonValue::String(_)) | ("Boolean", JsonValue::Bool(_)) => Some(value.clone()),
        ("Int" | "Float", JsonValue::Number(_)) => to_response(scalar, value),
        ("Int" | "Float" | "String" | "Boolean", _) => None,
        _ => convert(scalar, value),
    }
}
/// How Java prints the value, if it has no large numbers.
fn java_text(value: &JsonValue) -> String {
    match value {
        JsonValue::String(text) => text.clone(),
        JsonValue::Array(items) => format!("[{}]", items.iter().map(java_text).collect::<Vec<_>>().join(", ")),
        JsonValue::Object(fields) => {
            let fields = fields.iter().map(|(name, value)| format!("{name}={}", java_text(value)));
            format!("{{{}}}", fields.collect::<Vec<_>>().join(", "))
        }
        other => other.to_string(),
    }
}
/// The value that a resolver gets for a literal. Only `JSON` can have variables inside of it, and one without a value
/// is a null there. `None` if it does not fit.
pub fn from_literal(scalar: &str, literal: &InputValue, variables: &Map<String, JsonValue>) -> Option<JsonValue> {
    if scalar == "JSON" {
        return json_literal(literal, variables);
    }
    let as_json = match literal {
        InputValue::Int(value) => (*value).into(),
        InputValue::Number(text) => JsonValue::Number(text.parse().ok()?),
        InputValue::Float(value) => (*value).into(),
        InputValue::String(text) => text.as_str().into(),
        InputValue::Boolean(value) => (*value).into(),
        _ => return None,
    };
    let is_integer = as_json.as_number().is_some_and(|number| is_integer_text(&number.to_string()));
    match scalar {
        // A literal such as `1.0` is never an integer.
        "Int" | "Short" | "Byte" if !is_integer => None,
        "Int" => integer_within(&as_json, i32::MIN.into(), i32::MAX.into()),
        "Long" if !is_integer => as_json.as_str()?.parse::<i64>().ok().map(Into::into),
        "ID" if is_integer => Some(Decimal::parse(&java_text(&as_json))?.integer()?.into()),
        "ID" => as_json.as_str().map(Into::into),
        "Float" => as_json.as_number().and_then(|number| float(&number.to_string())),
        "String" => as_json.as_str().map(Into::into),
        "Boolean" => as_json.as_bool().map(Into::into),
        _ => convert(scalar, &as_json),
    }
}
fn json_literal(literal: &InputValue, variables: &Map<String, JsonValue>) -> Option<JsonValue> {
    let nested = |value| json_literal(value, variables);
    Some(match literal {
        InputValue::Null => JsonValue::Null,
        InputValue::Int(value) => (*value).into(),
        InputValue::Number(text) => JsonValue::Number(text.parse().ok()?),
        InputValue::Float(value) => (*value).into(),
        InputValue::String(text) | InputValue::Enum(text) => text.as_str().into(),
        InputValue::Boolean(value) => (*value).into(),
        InputValue::List(items) => JsonValue::Array(items.iter().map(nested).collect::<Option<_>>()?),
        InputValue::Object(fields) => {
            let fields = fields.iter().map(|(name, value)| Some((name.clone(), nested(value)?)));
            JsonValue::Object(fields.collect::<Option<Map<_, _>>>()?)
        }
        InputValue::Variable(name) => variables.get(name).cloned().unwrap_or_default(),
    })
}

/// What a response has for a value that a resolver gave. `None` if it cannot be converted.
pub fn to_response(scalar: &str, value: &JsonValue) -> Option<JsonValue> {
    match (scalar, value) {
        ("Int", _) => integer_within(value, i32::MIN.into(), i32::MAX.into()),
        ("Float", _) => float(&number_text(value)?),
        ("String" | "ID", _) => Some(java_text(value).into()),
        ("Boolean", JsonValue::Bool(_)) => Some(value.clone()),
        ("Boolean", JsonValue::Number(number)) => {
            Some((!Decimal::parse(&number.to_string())?.digits.is_empty()).into())
        }
        ("Boolean", JsonValue::String(text)) => match text.to_lowercase().as_str() {
            "true" => Some(true.into()),
            "false" => Some(false.into()),
            _ => None,
        },
        ("Boolean", _) => None,
        // JavaScript cannot hold all of them as numbers.
        ("Long", _) => convert(scalar, value).map(|value| value.to_string().into()),
        ("DateTime", JsonValue::String(text)) => moment(text).map(|moment| moment.with_milliseconds().into()),
        ("Time", JsonValue::String(text)) => time(text, false).map(|time| time.shortest().into()),
        _ => convert(scalar, value),
    }
}

/// The conversion of CortenQL's scalars, which is the same for variables and results except for how it is written.
fn convert(scalar: &str, value: &JsonValue) -> Option<JsonValue> {
    match scalar {
        "Long" => integer_within(value, i64::MIN, i64::MAX),
        "Short" => integer_within(value, i16::MIN.into(), i16::MAX.into()),
        "Byte" => integer_within(value, i8::MIN.into(), i8::MAX.into()),
        "BigInteger" => Some(JsonValue::Number(Decimal::parse(&number_text(value)?)?.integer()?.parse().ok()?)),
        "BigDecimal" => Some(JsonValue::Number(written_number(&number_text(value)?)?)),
        "Date" => date(value.as_str()?).map(Into::into),
        "DateTime" => moment(value.as_str()?).map(|_| value.clone()),
        "Time" => time(value.as_str()?, false).map(|_| value.clone()),
        "JSON" => Some(value.clone()),
        _ => None,
    }
}

// ------------------------------------------------------------------------------------------- numbers

/// A decimal number: the digits, without zeros at either end, times a power of ten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decimal {
    is_negative: bool,
    digits: String,
    exponent: i64,
}
impl Decimal {
    /// Reads what `java.math.BigDecimal` reads, if the digits are ASCII.
    pub fn parse(text: &str) -> Option<Self> {
        let (mantissa, exponent) = match text.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
            None => (text, 0),
        };
        let unsigned = mantissa.strip_prefix(['+', '-']).unwrap_or(mantissa);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let all = whole.to_owned() + fraction;
        if all.is_empty() || !all.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let digits = all.trim_end_matches('0');
        let removed = (all.len() - digits.len()) as i64;
        let digits = digits.trim_start_matches('0').to_owned();
        if digits.is_empty() {
            return Some(Self { is_negative: false, digits, exponent: 0 });
        }
        let exponent = i64::from(exponent) - fraction.len() as i64 + removed;
        Some(Self { is_negative: mantissa.starts_with('-'), digits, exponent })
    }
    /// The whole number as text, if it is one of a size that can be written.
    fn integer(&self) -> Option<String> {
        if self.digits.is_empty() {
            return Some("0".to_owned());
        }
        let zeros = usize::try_from(self.exponent).ok().filter(|zeros| *zeros < 10_000)?;
        let sign = if self.is_negative { "-" } else { "" };
        Some(format!("{sign}{}{}", self.digits, "0".repeat(zeros)))
    }
    /// The one way to write this number that all equal numbers share.
    pub fn canonical(&self) -> String {
        match self.integer() {
            Some(integer) if integer.len() < 100 => integer,
            None if (-100..0).contains(&self.exponent) => {
                let decimals = self.exponent.unsigned_abs() as usize;
                let padded = format!("{:0>1$}", self.digits, decimals + 1);
                let (whole, fraction) = padded.split_at(padded.len() - decimals);
                format!("{}{whole}.{fraction}", if self.is_negative { "-" } else { "" })
            }
            _ => format!("{}{}e{}", if self.is_negative { "-" } else { "" }, self.digits, self.exponent),
        }
    }
}
fn is_integer_text(text: &str) -> bool {
    !text.contains(['.', 'e', 'E'])
}
fn number_text(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::Number(number) => Some(number.to_string()),
        JsonValue::String(text) => Some(text.clone()),
        _ => None,
    }
}
fn integer_within(value: &JsonValue, min: i64, max: i64) -> Option<JsonValue> {
    let value: i64 = Decimal::parse(&number_text(value)?)?.integer()?.parse().ok()?;
    (min..=max).contains(&value).then(|| value.into())
}
fn float(text: &str) -> Option<JsonValue> {
    Decimal::parse(text)?;
    // Not finite is not a JSON number.
    Number::from_f64(text.parse().ok()?).map(JsonValue::Number)
}
/// The number with the digits that it was written with, in the syntax of JSON.
fn written_number(text: &str) -> Option<Number> {
    let decimal = Decimal::parse(text)?;
    text.parse().or_else(|_| decimal.canonical().parse()).ok()
}

// -------------------------------------------------------------------------------------- dates and times

struct Time {
    to_seconds: String,
    /// Without zeros at the end.
    fraction: String,
    offset: String,
}
impl Time {
    fn shortest(&self) -> String {
        let point = if self.fraction.is_empty() { "" } else { "." };
        format!("{}{point}{}{}", self.to_seconds, self.fraction, self.offset)
    }
}
struct Moment {
    date: String,
    time: Time,
}
impl Moment {
    /// Responses always have three digits.
    fn with_milliseconds(&self) -> String {
        let Time { to_seconds, fraction, offset } = &self.time;
        format!("{}T{to_seconds}.{:0<3}{offset}", self.date, fraction.get(..3).unwrap_or(fraction))
    }
}
/// Exactly so many digits at the start, and the rest.
fn digits(text: &str, count: usize) -> Option<(u32, &str)> {
    let (digits, rest) = text.split_at_checked(count)?;
    let is_number = digits.bytes().all(|byte| byte.is_ascii_digit());
    is_number.then(|| digits.parse().ok().map(|number| (number, rest)))?
}
/// The start of the text as a date: the year, the month, the day, how many days the month has, and the rest.
fn date_parts(text: &str) -> Option<(u32, u32, u32, u32, &str)> {
    let (year, rest) = match text.strip_prefix('+') {
        // Only years that need it have a sign.
        Some(long) => digits(long, long.find('-').filter(|length| (5..=9).contains(length))?)?,
        None => digits(text, 4)?,
    };
    let (month, rest) = digits(rest.strip_prefix('-')?, 2)?;
    let (day, rest) = digits(rest.strip_prefix('-')?, 2)?;
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if is_leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    (day >= 1).then_some((year, month, day, days, rest))
}
/// `yyyy-MM-dd`. A day up to the 31st that the month does not have becomes its last.
fn date(text: &str) -> Option<String> {
    let (year, month, day, days, rest) = date_parts(text)?;
    let sign = if year > 9999 { "+" } else { "" };
    let is_date = rest.is_empty() && day <= 31 && year >= 1;
    is_date.then(|| format!("{sign}{year:04}-{month:02}-{:02}", day.min(days)))
}
fn moment(text: &str) -> Option<Moment> {
    let (_, _, day, days, rest) = date_parts(text)?;
    let date = &text[..text.len() - rest.len()];
    let time = time(rest.strip_prefix(['T', 't'])?, true)?;
    (day <= days).then(|| Moment { date: date.to_owned(), time })
}
/// `HH:mm`, seconds with a fraction of up to nine digits, and `Z` or an offset. `is_moment` says that it follows a
/// date. There an offset need not have minutes.
fn time(text: &str, is_moment: bool) -> Option<Time> {
    let (hour, rest) = digits(text, 2)?;
    let (minute, mut rest) = digits(rest.strip_prefix(':')?, 2)?;
    let (mut second, mut fraction) = (0, "");
    if let Some(after) = rest.strip_prefix(':') {
        (second, rest) = digits(after, 2)?;
        if let Some(after) = rest.strip_prefix('.') {
            (fraction, rest) = after.split_at(after.find(|c: char| !c.is_ascii_digit())?);
        }
    }
    if hour > 23 || minute > 59 || second > 59 || fraction.len() > 9 {
        return None;
    }
    let fraction = fraction.trim_end_matches('0').to_owned();
    Some(Time { to_seconds: format!("{hour:02}:{minute:02}:{second:02}"), fraction, offset: offset(rest, is_moment)? })
}
/// `Z`, or hours, minutes and seconds. Responses only have the first two.
fn offset(text: &str, is_moment: bool) -> Option<String> {
    if text.eq_ignore_ascii_case("z") {
        return Some("Z".to_owned());
    }
    let parts: Vec<_> = text.strip_prefix(['+', '-'])?.split(':').collect();
    let is_number = |part: &&str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
    if !parts.iter().all(is_number) || parts.len() > 3 || parts.len() < 2 && !is_moment {
        return None;
    }
    let number = |index: usize| parts.get(index).map_or(0, |part| part.parse().unwrap_or(0));
    let (hours, minutes, seconds): (u32, u32, u32) = (number(0), number(1), number(2));
    // "Negative zero offset is not allowed"
    if is_moment && text == "-00:00"
        || minutes > 59
        || seconds > 59
        || (hours * 60 + minutes) * 60 + seconds > 18 * 3600
    {
        return None;
    }
    Some(if hours + minutes == 0 { "Z".to_owned() } else { format!("{}{hours:02}:{minutes:02}", &text[..1]) })
}

/// The one way to write a `DateTime` or a `Time` that equal ones share.
pub fn shortest_time(scalar: &str, value: &JsonValue) -> Option<String> {
    let text = value.as_str()?;
    if scalar == "Time" {
        return Some(time(text, false)?.shortest());
    }
    moment(text).map(|Moment { date, time }| format!("{date}T{}", time.shortest()))
}

/// The JSON with every number in its canonical form and the keys of objects in order.
pub fn canonical(value: &JsonValue) -> String {
    fn sorted(value: &JsonValue) -> String {
        match value {
            JsonValue::Number(number) => {
                let text = number.to_string();
                Decimal::parse(&text).map_or(text, |number| number.canonical())
            }
            JsonValue::Array(items) => format!("[{}]", items.iter().map(sorted).collect::<Vec<_>>().join(",")),
            JsonValue::Object(fields) => canonical_object(fields),
            other => other.to_string(),
        }
    }
    fn canonical_object(fields: &JsonMap) -> String {
        let mut fields: Vec<_> = fields.iter().collect();
        fields.sort_by_key(|(name, _)| *name);
        let fields =
            fields.into_iter().map(|(name, value)| format!("{}:{}", JsonValue::from(name.as_str()), sorted(value)));
        format!("{{{}}}", fields.collect::<Vec<_>>().join(","))
    }
    sorted(value)
}
