//! [`OutputValue`]: the conversion between Rust values and the values of the fields of objects.
use apollo_compiler::ast::Type;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_errors::error::Error;
use cortenql_errors::types::UsageError;

use crate::api::context::Context;

/// A Rust type that fields of objects can have.
pub trait OutputValue: Sized + Send {
    /// The type without `Option`.
    type NonNull: OutputValue;

    /// Whether the value is read as null.
    fn is_null(value: &EngineValue) -> bool {
        value.is_null()
    }
    /// The value for null. Only an `Option` has one.
    fn from_null(graphql_type: &Type) -> Result<Self, Error> {
        Err(null_for_non_null(graphql_type))
    }
    /// Converts a value that is not null. `graphql_type` is the type of the field, or of an item of its list.
    fn from_engine(context: &Context, graphql_type: &Type, value: &EngineValue) -> Result<Self, Error>;
    /// The value as the engine keeps it.
    fn to_engine(self, context: &Context) -> Result<EngineValue, Error>;

    /// Converts a value that can be null: [`from_null`](Self::from_null) for null, and otherwise
    /// [`from_engine`](Self::from_engine).
    fn read(context: &Context, graphql_type: &Type, value: &EngineValue) -> Result<Self, Error> {
        if Self::is_null(value) {
            Self::from_null(graphql_type)
        } else {
            Self::from_engine(context, graphql_type, value)
        }
    }
}

/// A `UsageError` with this message: the module's code used the API in an invalid way.
pub(crate) fn usage_error(message: String) -> Error {
    UsageError::new(message, None).into()
}

/// The error for null where the type does not allow it.
pub(crate) fn null_for_non_null(graphql_type: &Type) -> Error {
    usage_error(format!("Got null value for non-null type {graphql_type}"))
}

impl<T: OutputValue> OutputValue for Option<T> {
    type NonNull = T::NonNull;

    fn is_null(value: &EngineValue) -> bool {
        T::is_null(value)
    }
    fn from_null(graphql_type: &Type) -> Result<Self, Error> {
        if graphql_type.is_non_null() {
            return Err(null_for_non_null(graphql_type));
        }
        Ok(None)
    }
    fn from_engine(context: &Context, graphql_type: &Type, value: &EngineValue) -> Result<Self, Error> {
        T::from_engine(context, graphql_type, value).map(Some)
    }
    fn to_engine(self, context: &Context) -> Result<EngineValue, Error> {
        self.map_or(Ok(EngineValue::Null), |value| value.to_engine(context))
    }
}

impl<T: OutputValue> OutputValue for Vec<T> {
    type NonNull = Self;

    fn from_engine(context: &Context, graphql_type: &Type, value: &EngineValue) -> Result<Self, Error> {
        let EngineValue::List(items) = value else {
            return Err(usage_error(format!("Got non-list value {value:?} for list type")));
        };
        items.iter().map(|item| T::read(context, graphql_type.item_type(), item)).collect()
    }
    fn to_engine(self, context: &Context) -> Result<EngineValue, Error> {
        let items: Result<Vec<_>, _> = self.into_iter().map(|item| item.to_engine(context)).collect();
        Ok(items?.into())
    }
}

/// What a builder accepts for a field, so that values of nullable fields need no `Some`.
pub trait IntoField<T> {
    /// The value as the type of the field.
    fn into_field(self) -> T;
}
impl<T> IntoField<T> for T {
    fn into_field(self) -> T {
        self
    }
}
impl<T> IntoField<Option<T>> for T {
    fn into_field(self) -> Option<T> {
        Some(self)
    }
}
impl IntoField<String> for &str {
    fn into_field(self) -> String {
        self.to_owned()
    }
}
impl IntoField<Option<String>> for &str {
    fn into_field(self) -> Option<String> {
        Some(self.to_owned())
    }
}
impl<T> IntoField<Vec<Option<T>>> for Vec<T> {
    fn into_field(self) -> Vec<Option<T>> {
        self.into_iter().map(Some).collect()
    }
}
impl<T> IntoField<Option<Vec<Option<T>>>> for Vec<T> {
    fn into_field(self) -> Option<Vec<Option<T>>> {
        Some(self.into_field())
    }
}
