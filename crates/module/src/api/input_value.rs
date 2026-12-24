//! [`InputValue`]: the conversion between Rust values and the values of arguments and input fields.
use apollo_compiler::ast::Type;
use cortenql_errors::throwable::Throwable;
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
    fn from_null(ty: &Type) -> Result<Self, Throwable> {
        Err(null_for_non_null(ty))
    }
    /// Converts a coerced value that is not null.
    fn from_json(context: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable>;
    /// The internal form of the value, as the engine keeps it in arguments and variables.
    fn to_json(self, context: &Context) -> Result<Value, Throwable>;

    /// Converts a coerced value that can be null: [`from_null`](Self::from_null) for null, and otherwise
    /// [`from_json`](Self::from_json).
    fn read(context: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable> {
        if Self::is_null(value) {
            Self::from_null(ty)
        } else {
            Self::from_json(context, ty, value)
        }
    }
}

impl<T: InputValue> InputValue for Option<T> {
    fn is_null(value: &Value) -> bool {
        T::is_null(value)
    }
    fn from_null(ty: &Type) -> Result<Self, Throwable> {
        if ty.is_non_null() {
            return Err(null_for_non_null(ty));
        }
        Ok(None)
    }
    fn from_json(context: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable> {
        T::from_json(context, ty, value).map(Some)
    }
    fn to_json(self, context: &Context) -> Result<Value, Throwable> {
        self.map_or(Ok(Value::Null), |value| value.to_json(context))
    }
}

impl<T: InputValue> InputValue for Vec<T> {
    fn from_json(context: &Context, ty: &Type, value: &Value) -> Result<Self, Throwable> {
        let Value::Array(items) = value else {
            return Err(usage_error(format!("Got non-list value {value} for list type")));
        };
        items.iter().map(|item| T::read(context, ty.item_type(), item)).collect()
    }
    fn to_json(self, context: &Context) -> Result<Value, Throwable> {
        let items: Result<Vec<_>, _> = self.into_iter().map(|item| item.to_json(context)).collect();
        Ok(Value::Array(items?))
    }
}

/// Fails if the value has null where its type does not allow that. Does not look into input objects,
/// since those were checked when they were built.
pub(crate) fn check_nulls(ty: &Type, value: &Value) -> Result<(), Throwable> {
    match value {
        Value::Null if ty.is_non_null() => Err(null_for_non_null(ty)),
        Value::Array(items) if ty.is_list() => items.iter().try_for_each(|item| check_nulls(ty.item_type(), item)),
        _ => Ok(()),
    }
}
