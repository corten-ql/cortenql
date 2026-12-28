//! The Rust types of the scalars.
//!
//! | GraphQL | Rust |
//! |---|---|
//! | `Int`, `Short`, `Byte`, `Long` | [`i32`], [`i16`], [`i8`], [`i64`] |
//! | `Float`, `Boolean`, `String` | [`f64`], [`bool`], [`String`] |
//! | `ID` | [`GlobalID`] for the ID of a node, and [`String`] otherwise |
//! | `Date`, `DateTime`, `Time` | [`NaiveDate`], [`DateTime<Utc>`], [`OffsetTime`] |
//! | `BigInteger`, `BigDecimal` | [`BigInteger`], [`BigDecimal`] |
//! | `JSON` and unknown scalars | [`serde_json::Value`] |
//! | `BackingData` | [`BackingData`] with the type in the directive |
use std::any::{type_name, Any};
use std::fmt;
use std::ops::Deref;
use std::str::FromStr;
use std::sync::Arc;

use apollo_compiler::ast::Type;
use chrono::{DateTime, FixedOffset, NaiveTime, SecondsFormat, Utc};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::scalars::scalar_type;
use serde_json::{Number, Value};

use crate::api::context::Context;
use crate::api::global_id::GlobalID;
use crate::api::input_value::InputValue;
use crate::api::output_value::{usage_error, OutputValue};
use crate::api::reflect::NodeOutput;

pub use chrono::NaiveDate;
pub use serde_json::Value as JsonValue;
/// A point in time, the Rust type of the scalar `DateTime`.
pub type UtcDateTime = DateTime<Utc>;

/// Conversion from and to the internal form of a scalar.
trait Scalar: Sized {
    fn parse(value: &Value) -> Option<Self>;
    fn format(self) -> Option<Value>;
}

/// Reads a scalar from its internal form. Fails with a `UsageException` if it has another form.
fn parse<T: Scalar>(ty: &Type, value: &Value) -> Result<T, Throwable> {
    T::parse(value)
        .ok_or_else(|| usage_error(format!("Failed to parse value {value} for scalar type {}", ty.inner_named_type())))
}
/// The internal form of a scalar. Fails with a `UsageException` if the value has none, such as NaN.
fn format<T: Scalar>(value: T) -> Result<Value, Throwable> {
    value.format().ok_or_else(|| usage_error(format!("Value cannot be converted from {}", type_name::<T>())))
}

macro_rules! scalar_values {
    ($($type:ty),*) => {$(
        impl InputValue for $type {
            fn from_json(_: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable> {
                parse(ty, value)
            }
            /// The JSON of a scalar value of the engine. Fails if the value is not a scalar.
            fn to_json(self, _: &Context) -> Result<Value, Throwable> {
                format(self)
            }
        }
        impl OutputValue for $type {
            type NonNull = Self;

            fn from_engine(_: &Context, ty: &Type, value: &EngineValue) -> Result<Self, Throwable> {
                parse(ty, &scalar_type(ty.inner_named_type()).parse_value(&to_json(ty, value)?)?)
            }
            fn to_engine(self, _: &Context) -> Result<EngineValue, Throwable> {
                format(self).map(EngineValue::from)
            }
        }
    )*};
}
scalar_values!(i8, i16, i32, i64, f64, bool, String, NaiveDate, DateTime<Utc>, OffsetTime, BigInteger, BigDecimal);

fn to_json(ty: &Type, value: &EngineValue) -> Result<Value, Throwable> {
    let error = || usage_error(format!("Failed to parse value {value:?} for scalar type {}", ty.inner_named_type()));
    value.to_json().ok_or_else(error)
}

macro_rules! integers {
    ($($type:ty),*) => {$(
        impl Scalar for $type {
            fn parse(value: &Value) -> Option<Self> {
                value.as_i64()?.try_into().ok()
            }
            fn format(self) -> Option<Value> {
                Some(self.into())
            }
        }
    )*};
}
integers!(i8, i16, i32, i64);

impl Scalar for f64 {
    fn parse(value: &Value) -> Option<Self> {
        value.as_f64()
    }
    /// `None` for infinite numbers and NaN.
    fn format(self) -> Option<Value> {
        Number::from_f64(self).map(Value::Number)
    }
}
impl Scalar for bool {
    fn parse(value: &Value) -> Option<Self> {
        value.as_bool()
    }
    fn format(self) -> Option<Value> {
        Some(self.into())
    }
}
impl Scalar for String {
    fn parse(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }
    fn format(self) -> Option<Value> {
        Some(self.into())
    }
}
impl Scalar for NaiveDate {
    fn parse(value: &Value) -> Option<Self> {
        value.as_str()?.parse().ok()
    }
    fn format(self) -> Option<Value> {
        Some(self.to_string().into())
    }
}
impl Scalar for DateTime<Utc> {
    /// Seconds may be missing, which RFC 3339 does not allow.
    fn parse(value: &Value) -> Option<Self> {
        let text = value.as_str()?;
        let (date, time) = text.split_once(['T', 't'])?;
        let OffsetTime { time, offset } = time.parse().ok()?;
        let local = date.parse::<NaiveDate>().ok()?.and_time(time);
        Some(local.and_local_timezone(offset).single()?.to_utc())
    }
    fn format(self) -> Option<Value> {
        Some(self.to_rfc3339_opts(SecondsFormat::AutoSi, true).into())
    }
}

/// A time of day with an offset from UTC, the Rust type of the scalar `Time`.
///
/// It is written as `10:15:30+01:00`, or with `Z` for UTC. Reading also accepts times without seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OffsetTime {
    /// The local time of day.
    pub time: NaiveTime,
    /// How far the local time is ahead of UTC.
    pub offset: FixedOffset,
}
impl fmt::Display for OffsetTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.offset.local_minus_utc() == 0 {
            write!(f, "{}Z", self.time)
        } else {
            write!(f, "{}{}", self.time, self.offset)
        }
    }
}
impl FromStr for OffsetTime {
    type Err = Throwable;

    fn from_str(text: &str) -> Result<Self, Throwable> {
        let parse = || {
            let offset_start = text.find(['Z', 'z', '+', '-'])?;
            let (time, offset) = text.split_at(offset_start);
            // The scalar accepts a dot without digits after the seconds, as Java does.
            let time = time.strip_suffix('.').filter(|time| time.len() == "10:15:30".len()).unwrap_or(time);
            let time = time.parse().or_else(|_| NaiveTime::parse_from_str(time, "%H:%M")).ok()?;
            Some(Self { time, offset: parse_offset(offset)? })
        };
        parse().ok_or_else(|| IllegalArgumentException(format!("Text '{text}' could not be parsed as a time")).into())
    }
}
/// Parses `Z`, `+01`, `+01:30` and `+01:30:15`, up to 18 hours as in the schema.
fn parse_offset(text: &str) -> Option<FixedOffset> {
    if text.eq_ignore_ascii_case("z") {
        return FixedOffset::east_opt(0);
    }
    let (is_negative, digits) = match text.split_at_checked(1)? {
        ("+", digits) => (false, digits),
        ("-", digits) => (true, digits),
        // Such as `Z01`.
        _ => return None,
    };
    let mut units = [3600, 60, 1].into_iter();
    let mut seconds = 0;
    for part in digits.split(':') {
        let is_number = part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
        let number: i32 = part.parse().ok().filter(|number| is_number && *number < 60)?;
        seconds += number * units.next()?;
    }
    if seconds > 18 * 3600 {
        return None;
    }
    FixedOffset::east_opt(if is_negative { -seconds } else { seconds })
}
impl Scalar for OffsetTime {
    fn parse(value: &Value) -> Option<Self> {
        value.as_str()?.parse().ok()
    }
    fn format(self) -> Option<Value> {
        Some(self.to_string().into())
    }
}

macro_rules! numbers {
    ($($(#[$doc:meta])* $name:ident, $is_valid:expr;)*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(Number);
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
        impl FromStr for $name {
            type Err = Throwable;

            fn from_str(text: &str) -> Result<Self, Throwable> {
                let number = text.parse().ok().filter($is_valid);
                let invalid = || IllegalArgumentException(format!("'{text}' is not a {}", stringify!($name))).into();
                number.map(Self).ok_or_else(invalid)
            }
        }
        impl From<i64> for $name {
            fn from(value: i64) -> Self {
                Self(value.into())
            }
        }
        impl Scalar for $name {
            fn parse(value: &Value) -> Option<Self> {
                let Value::Number(number) = value else { return None };
                Some(number).filter(|number| $is_valid(number)).cloned().map(Self)
            }
            fn format(self) -> Option<Value> {
                Some(self.0.into())
            }
        }
    )*};
}
numbers! {
    /// An integer of any size. Use [`Display`](fmt::Display) and [`FromStr`] to convert it to the
    /// type of a library for such numbers.
    BigInteger, |number: &Number| !number.to_string().contains(['.', 'e', 'E']);
    /// A decimal number of any size, with all its digits.
    BigDecimal, |_: &Number| true;
}

impl InputValue for Value {
    fn from_json(_: &Context, _: &Type, value: &Value) -> Result<Self, Throwable> {
        Ok(value.clone())
    }
    fn to_json(self, _: &Context) -> Result<Value, Throwable> {
        Ok(self)
    }
}
impl OutputValue for Value {
    type NonNull = Self;

    fn from_engine(_: &Context, ty: &Type, value: &EngineValue) -> Result<Self, Throwable> {
        to_json(ty, value)
    }
    fn to_engine(self, _: &Context) -> Result<EngineValue, Throwable> {
        Ok(if self.is_null() { EngineValue::Null } else { EngineValue::Scalar(self) })
    }
}

impl<T: NodeOutput> InputValue for GlobalID<T> {
    fn from_json(context: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable> {
        context.deserialize_global_id(&parse::<String>(ty, value)?)
    }
    fn to_json(self, context: &Context) -> Result<Value, Throwable> {
        Ok(context.serialize_global_id(&self).into())
    }
}
impl<T: NodeOutput> OutputValue for GlobalID<T> {
    type NonNull = Self;

    fn from_engine(context: &Context, ty: &Type, value: &EngineValue) -> Result<Self, Throwable> {
        context.deserialize_global_id(&parse::<String>(ty, &to_json(ty, value)?)?)
    }
    fn to_engine(self, context: &Context) -> Result<EngineValue, Throwable> {
        self.to_json(context).map(EngineValue::from)
    }
}

/// The value of a field of type `BackingData`, which clients can not see and which can have any Rust type.
/// A resolver uses it to give data to other resolvers that require the field. Dereferences to the value.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # struct Cast;
/// # impl Cast {
/// #     fn characters_of(&self, film: &str) -> Vec<String> {
/// #         vec![]
/// #     }
/// # }
/// #[resolver(object = "id")]
/// async fn cast_data(ctx: FieldContext<film::CastData>, cast: &Cast) -> FieldResult<film::CastData> {
///     let id = ctx.object_value().await?.id_or_throw()?;
///     let character_ids = cast.characters_of(id.internal_id());
///     Ok(Some(BackingData::new(FilmCastData { character_ids })))
/// }
/// # fn main() {}
/// ```
pub struct BackingData<T>(Arc<T>);
impl<T> BackingData<T> {
    /// Wraps a value so that it can be the value of a field.
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}
impl<T> Clone for BackingData<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Deref for BackingData<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: Any + Send + Sync> OutputValue for BackingData<T> {
    type NonNull = Self;

    fn from_engine(_: &Context, _: &Type, value: &EngineValue) -> Result<Self, Throwable> {
        let data = match value {
            EngineValue::Opaque(data) => data.clone().downcast::<T>().ok(),
            _ => None,
        };
        data.map(Self).ok_or_else(|| {
            let expected = type_name::<T>();
            usage_error(format!("Expected backing data value to be of type {expected}, got {value:?}"))
        })
    }
    fn to_engine(self, _: &Context) -> Result<EngineValue, Throwable> {
        Ok(EngineValue::Opaque(self.0))
    }
}
