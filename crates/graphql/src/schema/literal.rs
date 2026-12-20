//! Constant values in a schema: default values and the arguments of applied directives.
use std::fmt;

use apollo_compiler::ast::Value;
use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::IllegalArgumentException;

/// Numbers keep their text, so that no precision is lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    /// `null`.
    Null,
    /// `true` or `false`.
    Boolean(bool),
    /// A string, held without quotes or escapes.
    String(String),
    /// An integer, as text.
    Int(IntLiteral),
    /// A number with a fraction or exponent, as text.
    Float(FloatLiteral),
    /// An enum value, by name.
    Enum(EnumLiteral),
    /// A list of literals.
    List(Vec<Literal>),
    /// An input object: field names to literals, in the order written.
    Object(IndexMap<String, Literal>),
}

/// Text that matches the `IntValue` grammar.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IntLiteral(String);
/// Text that matches the `FloatValue` grammar.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FloatLiteral(String);
/// A name other than `true`, `false` and `null`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnumLiteral(String);

/// The text after an integer, such as `-12`, if there is one.
fn after_integer(text: &str) -> Option<&str> {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    unsigned.strip_prefix('0').or_else(|| after_digits(unsigned))
}
/// The text after one or more digits, or `None` when `text` does not start with a digit.
fn after_digits(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    (rest.len() < text.len()).then_some(rest)
}
/// The text after an integer with an optional fraction and exponent.
fn after_number(text: &str) -> Option<&str> {
    let mut rest = after_integer(text)?;
    if let Some(fraction) = rest.strip_prefix('.') {
        rest = after_digits(fraction)?;
    }
    if let Some(exponent) = rest.strip_prefix(['e', 'E']) {
        rest = after_digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent))?;
    }
    Some(rest)
}

impl IntLiteral {
    /// Checks that `text` is an integer: an optional `-`, then `0` or digits without a leading zero. Fails
    /// with an `IllegalArgumentException` otherwise.
    pub fn new(text: &str) -> Result<Self, IllegalArgumentException> {
        match after_integer(text) {
            Some("") => Ok(Self(text.into())),
            _ => Err(IllegalArgumentException::new(format!("Invalid GraphQL IntValue literal: '{text}'"))),
        }
    }
    /// The number as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl FloatLiteral {
    /// Checks that `text` is a number with a fraction, an exponent or both. Fails with an
    /// `IllegalArgumentException` otherwise, also for a plain integer.
    pub fn new(text: &str) -> Result<Self, IllegalArgumentException> {
        if after_number(text) != Some("") {
            return Err(IllegalArgumentException::new(format!("Invalid GraphQL FloatValue literal: '{text}'")));
        }
        if !text.contains(['.', 'e', 'E']) {
            let message = format!("GraphQL FloatValue must have fractional or exponent part: '{text}'");
            return Err(IllegalArgumentException::new(message));
        }
        Ok(Self(text.into()))
    }
    /// The number as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl EnumLiteral {
    /// Checks that `text` is a valid name other than `true`, `false` and `null`. Fails with an
    /// `IllegalArgumentException` otherwise.
    pub fn new(text: &str) -> Result<Self, IllegalArgumentException> {
        let invalid = |why| {
            let message = format!("Invalid GraphQL EnumValue literal: '{text}' ({why})");
            Err(IllegalArgumentException::new(message))
        };
        if !apollo_compiler::Name::is_valid_syntax(text) {
            return invalid("must be a valid Name");
        }
        if ["true", "false", "null"].contains(&text) {
            return invalid("cannot be true, false, or null");
        }
        Ok(Self(text.into()))
    }
    /// The name of the enum value.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Literal {
    /// The text of a string literal. `None` for every other kind, enum values included.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }
    /// The value of a boolean literal.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            _ => None,
        }
    }
    /// The items of a list literal.
    pub fn as_list(&self) -> Option<&[Literal]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }
}

/// Fails for a variable, which a constant cannot have.
impl TryFrom<&Value> for Literal {
    type Error = IllegalArgumentException;
    fn try_from(value: &Value) -> Result<Self, IllegalArgumentException> {
        Ok(match value {
            Value::Null => Self::Null,
            Value::Boolean(value) => Self::Boolean(*value),
            Value::String(text) => Self::String(text.clone()),
            Value::Int(number) => Self::Int(IntLiteral::new(number.as_str())?),
            Value::Float(number) => Self::Float(FloatLiteral::new(number.as_str())?),
            Value::Enum(name) => Self::Enum(EnumLiteral::new(name)?),
            Value::List(items) => {
                Self::List(items.iter().map(|item| Self::try_from(&**item)).collect::<Result<_, _>>()?)
            }
            Value::Object(fields) => {
                let fields = fields.iter().map(|(name, value)| Ok((name.to_string(), Self::try_from(&**value)?)));
                Self::Object(fields.collect::<Result<_, IllegalArgumentException>>()?)
            }
            Value::Variable(name) => {
                return Err(IllegalArgumentException::new(format!("Unknown Value type: variable ${name}")))
            }
        })
    }
}

/// The literal in GraphQL syntax.
impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Boolean(value) => write!(f, "{value}"),
            Self::String(text) => write_quoted(f, text),
            Self::Int(number) => f.write_str(&number.0),
            Self::Float(number) => f.write_str(&number.0),
            Self::Enum(name) => f.write_str(&name.0),
            Self::List(items) => {
                let items: Vec<_> = items.iter().map(Self::to_string).collect();
                write!(f, "[{}]", items.join(", "))
            }
            Self::Object(fields) => {
                let fields: Vec<_> = fields.iter().map(|(name, value)| format!("{name}: {value}")).collect();
                write!(f, "{{{}}}", fields.join(", "))
            }
        }
    }
}
/// Writes `text` as a GraphQL string, with quotes and escapes.
fn write_quoted(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    f.write_str("\"")?;
    for c in text.chars() {
        match c {
            '"' => f.write_str("\\\""),
            '\\' => f.write_str("\\\\"),
            '\u{8}' => f.write_str("\\b"),
            '\u{c}' => f.write_str("\\f"),
            '\n' => f.write_str("\\n"),
            '\r' => f.write_str("\\r"),
            '\t' => f.write_str("\\t"),
            c if u32::from(c) < 0x20 => write!(f, "\\u{:04x}", u32::from(c)),
            c => write!(f, "{c}"),
        }?;
    }
    f.write_str("\"")
}
