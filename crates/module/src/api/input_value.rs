//! [`InputValue`]: the conversion between Rust values and the values of arguments and input fields.
use apollo_compiler::ast::Type;
use cortenql_errors::error::Error;
use serde_json::Value;

use crate::api::context::Context;
use crate::api::output_value::{null_for_non_null, usage_error};

/// A Rust type that arguments and input fields can have.
pub trait InputValue: Sized + Send {
    /// Whether the value is read as null.
    fn is_null(value: &Value) -> bool {
        value.is_null()
    }
    /// The value for null. Only an `Option` has one.
    fn from_null(graphql_type: &Type) -> Result<Self, Error> {
        Err(null_for_non_null(graphql_type))
    }
    /// Converts a coerced value that is not null.
    fn from_json(context: &Context, graphql_type: &Type, value: &Value) -> Result<Self, Error>;
    /// The internal form of the value, as the engine keeps it in arguments and variables.
    fn to_json(self, context: &Context) -> Result<Value, Error>;

    /// Converts a coerced value that can be null: [`from_null`](Self::from_null) for null, and otherwise
    /// [`from_json`](Self::from_json).
    fn read(context: &Context, graphql_type: &Type, value: &Value) -> Result<Self, Error> {
        if Self::is_null(value) {
            Self::from_null(graphql_type)
        } else {
            Self::from_json(context, graphql_type, value)
        }
    }
}

impl<T: InputValue> InputValue for Option<T> {
    fn is_null(value: &Value) -> bool {
        T::is_null(value)
    }
    fn from_null(graphql_type: &Type) -> Result<Self, Error> {
        if graphql_type.is_non_null() {
            return Err(null_for_non_null(graphql_type));
        }
        Ok(None)
    }
    fn from_json(context: &Context, graphql_type: &Type, value: &Value) -> Result<Self, Error> {
        T::from_json(context, graphql_type, value).map(Some)
    }
    fn to_json(self, context: &Context) -> Result<Value, Error> {
        self.map_or(Ok(Value::Null), |value| value.to_json(context))
    }
}

impl<T: InputValue> InputValue for Vec<T> {
    fn from_json(context: &Context, graphql_type: &Type, value: &Value) -> Result<Self, Error> {
        let Value::Array(items) = value else {
            return Err(usage_error(format!("Got non-list value {value} for list type")));
        };
        items.iter().map(|item| T::read(context, graphql_type.item_type(), item)).collect()
    }
    fn to_json(self, context: &Context) -> Result<Value, Error> {
        let items: Result<Vec<_>, _> = self.into_iter().map(|item| item.to_json(context)).collect();
        Ok(Value::Array(items?))
    }
}

/// Fails if the value has null where its type does not allow that. Does not look into input objects,
/// since those were checked when they were built.
pub(crate) fn check_nulls(graphql_type: &Type, value: &Value) -> Result<(), Error> {
    match value {
        Value::Null if graphql_type.is_non_null() => Err(null_for_non_null(graphql_type)),
        Value::Array(items) if graphql_type.is_list() => {
            items.iter().try_for_each(|item| check_nulls(graphql_type.item_type(), item))
        }
        _ => Ok(()),
    }
}
