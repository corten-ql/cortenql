//! Input object types and the arguments of fields.
//!
//! The generated code has a struct for each input type and for the arguments of each field that has some.
//! [`InputBase`] holds their data, [`InputBuilder`] builds them, and [`ConnectionArguments`] reads the paging
//! arguments of connection fields.
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::schema::InputObjectType;
use apollo_compiler::Node;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::JsonMap;
use cortenql_errors::exceptions::{handle_framework_errors, FrameworkException, UsageException};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::values_resolver::literal_to_internal_value;
use serde_json::Value;

use crate::api::context::Context;
use crate::api::input_value::{check_nulls, InputValue};
use crate::api::output_value::usage_error;
use crate::api::reflect::{Field, GraphQLType};
use crate::api::support::connection_arguments_support::{
    backward_offset_limit, backward_requires_total_count, forward_offset_limit, multidirectional_offset_limit,
    multidirectional_requires_total_count, validate_backward, validate_forward, validate_multidirectional, OffsetLimit,
};
use crate::api::support::input_data_validator::validate_fields;

/// What every generated input and arguments type consists of. Two of them are equal if they have the
/// same data.
#[derive(Clone)]
pub struct InputBase {
    context: Context,
    input_type: Node<InputObjectType>,
    data: Arc<JsonMap>,
}
impl InputBase {
    /// Fails if a required field is missing. `data` has the internal form of the values.
    pub fn new(context: &Context, input_type: Node<InputObjectType>, data: Arc<JsonMap>) -> Result<Self, Throwable> {
        validate_fields(&input_type, &data).map_err(|e| {
            FrameworkException::new(format!("Failed to init {} ({})", input_type.name, e.client_message()), Some(e))
        })?;
        Ok(Self { context: context.clone(), input_type, data })
    }
    /// The values by field name, in their internal form. Fields that were not given are missing.
    pub fn data(&self) -> &JsonMap {
        &self.data
    }
    /// Reads a field, or its default value if it was not given.
    pub fn read<T: InputValue>(&self, field_name: &str) -> Result<T, Throwable> {
        let type_name = &self.input_type.name;
        handle_framework_errors(&format!("InputLikeBase.get failed for {type_name}.{field_name}"), || {
            let field = find_field(&self.input_type, field_name)?;
            let schema = self.context.schema().schema();
            match (self.data.get(field_name), &field.default_value) {
                (Some(value), _) => T::read(&self.context, &field.ty, value),
                (None, Some(default)) => {
                    let value = literal_to_internal_value(schema, &field.ty, default, &JsonMap::new())?;
                    T::read(&self.context, &field.ty, &value)
                }
                (None, None) => T::read(&self.context, &field.ty, &Value::Null),
            }
        })
    }
    /// Whether the field was given or has a default value.
    fn is_present(&self, field_name: &str) -> bool {
        let has_default = |field: &InputField| field.default_value.is_some();
        self.data.contains_key(field_name) || self.input_type.fields.get(field_name).is_some_and(has_default)
    }
}
impl PartialEq for InputBase {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl Eq for InputBase {}
impl fmt::Debug for InputBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:?}", self.input_type.name, self.data)
    }
}

/// The definition of a field of an input type.
type InputField = apollo_compiler::schema::Component<apollo_compiler::ast::InputValueDefinition>;

/// The definition of the field. A missing one is a `FrameworkException`, since generated code asks.
fn find_field<'a>(input_type: &'a InputObjectType, name: &str) -> Result<&'a InputField, Throwable> {
    let message = || format!("Field {name} not found on type {}", input_type.name);
    input_type.fields.get(name).ok_or_else(|| FrameworkException::new(message(), None).into())
}

/// An input object type, or the arguments of a field.
pub trait InputObject: GraphQLType + Clone + Send + Sync {
    /// The definition of this type: the input type of the schema, or one made from the arguments of a field.
    fn input_type(schema: &EngineSchema) -> Result<Node<InputObjectType>, Throwable>;
    /// Wraps the data. Does not check that it belongs to this type.
    fn from_base(base: InputBase) -> Self;
    /// The data behind this value.
    fn base(&self) -> &InputBase;

    /// Whether the field was given or has a default value. Tells apart null and a missing field.
    fn is_present<F: Field<Parent = Self>>(&self, _field: F) -> bool {
        self.base().is_present(F::NAME)
    }
}

/// An input object from its data in the internal form. Fails if a required field is missing.
#[doc(hidden)]
pub fn from_data<T: InputObject>(context: &Context, data: impl Into<Arc<JsonMap>>) -> Result<T, Throwable> {
    InputBase::new(context, T::input_type(context.schema())?, data.into()).map(T::from_base)
}
/// An input object from a JSON object in the internal form. Fails with a `UsageException` for other JSON.
#[doc(hidden)]
pub fn from_json<T: InputObject>(context: &Context, value: &Value) -> Result<T, Throwable> {
    let Value::Object(data) = value else {
        return Err(usage_error(format!("Got value {value} for input type {}", T::NAME)));
    };
    from_data(context, data.clone())
}

/// The arguments of a field.
pub trait Arguments: Clone + Send + Sync + 'static {
    /// Reads the arguments from their coerced values by name. Fails if a required argument is missing.
    fn from_data(context: &Context, data: Arc<JsonMap>) -> Result<Self, Throwable>;
    /// The values by name, in their internal form.
    fn to_data(&self) -> JsonMap;
}
/// The arguments of a field that has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoArguments;
impl Arguments for NoArguments {
    fn from_data(_: &Context, _: Arc<JsonMap>) -> Result<Self, Throwable> {
        Ok(Self)
    }
    fn to_data(&self) -> JsonMap {
        JsonMap::new()
    }
}

/// Builds an input object or arguments. As with objects, only the building reports errors.
pub struct InputBuilder<T> {
    context: Context,
    input_type: Result<Node<InputObjectType>, Throwable>,
    data: JsonMap,
    marker: PhantomData<fn() -> T>,
}
impl<T: InputObject> InputBuilder<T> {
    /// A builder without values.
    pub fn new(context: &Context) -> Self {
        let input_type = T::input_type(context.schema());
        Self { context: context.clone(), input_type, data: JsonMap::new(), marker: PhantomData }
    }
    /// A builder that starts with the values of an input object.
    pub fn from_input(input: &T) -> Self {
        let InputBase { context, input_type, data } = input.base().clone();
        Self { context, input_type: Ok(input_type), data: (*data).clone(), marker: PhantomData }
    }
    /// Sets a field. An unknown field, a value that can not be converted, or null for a non-null type makes
    /// [`build`](Self::build) fail.
    pub fn put(&mut self, field_name: &str, value: impl InputValue) {
        let Ok(input_type) = &self.input_type else { return };
        let message = format!("InputLikeBase.Builder.put failed for {}.{field_name}", input_type.name);
        let value = handle_framework_errors(&message, || {
            let field = find_field(input_type, field_name)?;
            let value = value.to_json(&self.context)?;
            check_nulls(&field.ty, &value)?;
            Ok(value)
        });
        match value {
            Ok(value) => {
                self.data.insert(field_name.into(), value);
            }
            Err(error) => self.input_type = Err(error),
        }
    }
    /// The input object. Fails with the first error of [`put`](Self::put), or with a `UsageException` if a
    /// required field is missing or a `@oneOf` type does not have exactly one field.
    pub fn build(self) -> Result<T, Throwable> {
        let input_type = self.input_type?;
        validate_fields(&input_type, &self.data).map_err(|e| {
            UsageException::new(format!("Failed to build {} ({})", input_type.name, e.client_message()), Some(e))
        })?;
        InputBase::new(&self.context, input_type, self.data.into()).map(T::from_base)
    }
}

/// The arguments of a connection field that say which page to return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paging {
    /// A field with only `first` and `after`.
    Forward {
        /// How many items the page has at most.
        first: Option<i32>,
        /// The cursor of the item before the page.
        after: Option<String>,
    },
    /// A field with only `last` and `before`.
    Backward {
        /// How many items the page has at most.
        last: Option<i32>,
        /// The cursor of the item after the page.
        before: Option<String>,
    },
    /// A field with all four arguments. A request can use those of one direction only.
    Multidirectional {
        /// How many items a forward page has at most.
        first: Option<i32>,
        /// The cursor of the item before a forward page.
        after: Option<String>,
        /// How many items a backward page has at most.
        last: Option<i32>,
        /// The cursor of the item after a backward page.
        before: Option<String>,
    },
}

/// The arguments of a field with a connection type that has arguments for pages.
pub trait ConnectionArguments: Arguments {
    /// The paging arguments as they were given. Fails if one of them can not be read.
    fn paging(&self) -> Result<Paging, Throwable>;

    /// Whether the offset depends on the number of items, as for the last items of a list. If so,
    /// use [`to_offset_limit_with_total`](Self::to_offset_limit_with_total).
    fn requires_total_count_for_offset_limit(&self) -> Result<bool, Throwable> {
        Ok(match self.paging()? {
            Paging::Forward { .. } => false,
            Paging::Backward { before, .. } => backward_requires_total_count(before.as_deref()),
            Paging::Multidirectional { first, after, last, before } => {
                multidirectional_requires_total_count(first, after.as_deref(), last, before.as_deref())
            }
        })
    }
    /// The offset and limit of the page that the arguments ask for. A page has `default_page_size` items if the
    /// arguments do not say.
    ///
    /// The offset is negative if it depends on the number of items. Fails with an `IllegalArgumentException` if
    /// the arguments are invalid, see [`validate`](Self::validate), or if `default_page_size` is not positive.
    fn to_offset_limit(&self, default_page_size: i32) -> Result<OffsetLimit, Throwable> {
        offset_limit(self.paging()?, None, default_page_size)
    }
    /// Like [`to_offset_limit`](Self::to_offset_limit), with the number of all items, so that the offset is never
    /// negative. Also fails if `total_count` is negative.
    fn to_offset_limit_with_total(&self, total_count: i32, default_page_size: i32) -> Result<OffsetLimit, Throwable> {
        offset_limit(self.paging()?, Some(total_count), default_page_size)
    }
    /// Fails with an `IllegalArgumentException` if the client asks for a page with more than `maximum` items. Call it
    /// before the items are loaded: without it, a client can ask for all of them at once.
    ///
    /// ```no_run
    /// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
    /// # fn example(ctx: FieldContext<query::AllCharactersConnection>) -> Result<()> {
    /// ctx.arguments().check_page_size(100)?;
    /// # Ok(())
    /// # }
    /// # fn main() {}
    /// ```
    fn check_page_size(&self, maximum: i32) -> Result<(), Throwable> {
        let (first, last) = match self.paging()? {
            Paging::Forward { first, .. } => (first, None),
            Paging::Backward { last, .. } => (None, last),
            Paging::Multidirectional { first, last, .. } => (first, last),
        };
        for (name, size) in [("first", first), ("last", last)] {
            if let Some(size) = size.filter(|size| *size > maximum) {
                let message = format!("{name} must be at most {maximum}, got: {size}");
                return Err(IllegalArgumentException(message).into());
            }
        }
        Ok(())
    }
    /// Fails with an `IllegalArgumentException` if a size is not positive, a cursor is not valid, or arguments of
    /// both directions are given.
    fn validate(&self) -> Result<(), Throwable> {
        match self.paging()? {
            Paging::Forward { first, after } => validate_forward(first, after.as_deref()),
            Paging::Backward { last, before } => validate_backward(last, before.as_deref()),
            Paging::Multidirectional { first, after, last, before } => {
                validate_multidirectional(first, after.as_deref(), last, before.as_deref())
            }
        }
    }
}

/// The offset and limit for these paging arguments, with the total count if it is known.
fn offset_limit(paging: Paging, total_count: Option<i32>, default_size: i32) -> Result<OffsetLimit, Throwable> {
    // Also if the client gives a size. Otherwise the mistake waits for the first client who does not.
    if default_size <= 0 {
        let message = format!("defaultPageSize must be positive, got: {default_size}");
        return Err(IllegalArgumentException(message).into());
    }
    if let Some(total_count) = total_count.filter(|count| *count < 0) {
        let message = format!("totalCount must be non-negative, got: {total_count}");
        return Err(IllegalArgumentException(message).into());
    }
    match paging {
        Paging::Forward { first, after } => forward_offset_limit(first, after.as_deref(), default_size),
        Paging::Backward { last, before } => backward_offset_limit(last, before.as_deref(), total_count, default_size),
        Paging::Multidirectional { first, after, last, before } => {
            multidirectional_offset_limit(first, after.as_deref(), last, before.as_deref(), total_count, default_size)
        }
    }
}
