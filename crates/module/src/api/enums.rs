//! Enum types of the schema as Rust enums.
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use serde_json::Value;

use crate::api::reflect::GraphQLType;

/// An enum type of the schema. Implemented by [`graphql_enum!`](crate::graphql_enum).
pub trait Enum: GraphQLType + Copy + Send + Sync {
    /// All values, with their names in the schema.
    const VALUES: &'static [(&'static str, Self)];

    /// The name of this value in the schema.
    fn name(self) -> &'static str;

    /// The value with this name in the schema, or `None` if the enum has none.
    fn from_name(name: &str) -> Option<Self> {
        Self::VALUES.iter().find(|(value_name, _)| *value_name == name).map(|(_, value)| *value)
    }
}

/// Besides null, this is `UNDEFINED` if the enum does not have that value.
#[doc(hidden)]
pub fn is_null<T: Enum>(value: &Value) -> bool {
    value.is_null() || value == "UNDEFINED" && T::from_name("UNDEFINED").is_none()
}

/// Like [`is_null`], for a value of the engine.
#[doc(hidden)]
pub fn is_engine_null<T: Enum>(value: &EngineValue) -> bool {
    match value {
        EngineValue::Scalar(value) => is_null::<T>(value),
        value => value.is_null(),
    }
}

/// The enum value for its name as JSON. Fails with an `IllegalArgumentException` if the enum has no such value.
#[doc(hidden)]
pub fn from_json<T: Enum>(value: &Value) -> Result<T, Throwable> {
    let found = value.as_str().and_then(T::from_name);
    let name = || value.as_str().map_or_else(|| value.to_string(), str::to_owned);
    found.ok_or_else(|| IllegalArgumentException(format!("No enum constant {}.{}", T::NAME, name())).into())
}

/// Like [`from_json`], for a value of the engine.
#[doc(hidden)]
pub fn from_engine<T: Enum>(value: &EngineValue) -> Result<T, Throwable> {
    match value {
        EngineValue::Scalar(value) => from_json(value),
        value => Err(IllegalArgumentException(format!("No enum constant {}.{value:?}", T::NAME)).into()),
    }
}
