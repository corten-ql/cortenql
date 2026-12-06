use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::schema::InputObjectType;
use apollo_compiler::Node;
use serde_json::Value;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::JsonMap;
use viaduct_errors::exceptions::{handle_framework_errors, FrameworkException, TenantUsageException};
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};
use viaduct_graphql::values_resolver::literal_to_internal_value;

use crate::context::Context;
use crate::input_value::{check_nulls, InputValue};
use crate::output_value::usage_error;
use crate::reflect::{Field, GraphQLType};
use crate::support::connection_arguments_support::{
    backward_offset_limit, backward_requires_total_count, forward_offset_limit, multidirectional_offset_limit,
    multidirectional_requires_total_count, validate_backward, validate_forward, validate_multidirectional, OffsetLimit,
};
use crate::support::input_data_validator::validate_fields;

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
    pub fn new(context: &Context, input_type: Node<InputObjectType>, data: JsonMap) -> Result<Self, Throwable> {
        validate_fields(&input_type, &data)
            .map_err(|e| FrameworkException::new(format!("Failed to init {} ({e})", input_type.name), Some(e)))?;
        Ok(Self { context: context.clone(), input_type, data: Arc::new(data) })
    }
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

type InputField = apollo_compiler::schema::Component<apollo_compiler::ast::InputValueDefinition>;

fn find_field<'a>(input_type: &'a InputObjectType, name: &str) -> Result<&'a InputField, Throwable> {
    let message = || format!("Field {name} not found on type {}", input_type.name);
    input_type.fields.get(name).ok_or_else(|| FrameworkException::new(message(), None).into())
}

/// An input object type, or the arguments of a field.
pub trait InputObject: GraphQLType + Clone + Send + Sync {
    fn input_type(schema: &EngineSchema) -> Result<Node<InputObjectType>, Throwable>;
    fn from_base(base: InputBase) -> Self;
    fn base(&self) -> &InputBase;

    /// Whether the field was given or has a default value. Tells apart null and a missing field.
    fn is_present<F: Field<Parent = Self>>(&self, _field: F) -> bool {
        self.base().is_present(F::NAME)
    }
}

#[doc(hidden)]
pub fn from_data<T: InputObject>(context: &Context, data: &JsonMap) -> Result<T, Throwable> {
    InputBase::new(context, T::input_type(context.schema())?, data.clone()).map(T::from_base)
}
#[doc(hidden)]
pub fn from_json<T: InputObject>(context: &Context, value: &Value) -> Result<T, Throwable> {
    let Value::Object(data) = value else {
        return Err(usage_error(format!("Got value {value} for input type {}", T::NAME)));
    };
    from_data(context, data)
}

/// The arguments of a field.
pub trait Arguments: Clone + Send + Sync + 'static {
    fn from_data(context: &Context, data: &JsonMap) -> Result<Self, Throwable>;
    fn to_data(&self) -> JsonMap;
}
/// The arguments of a field that has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoArguments;
impl Arguments for NoArguments {
    fn from_data(_: &Context, _: &JsonMap) -> Result<Self, Throwable> {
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
    pub fn new(context: &Context) -> Self {
        let input_type = T::input_type(context.schema());
        Self { context: context.clone(), input_type, data: JsonMap::new(), marker: PhantomData }
    }
    pub fn from_input(input: &T) -> Self {
        let InputBase { context, input_type, data } = input.base().clone();
        Self { context, input_type: Ok(input_type), data: (*data).clone(), marker: PhantomData }
    }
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
    pub fn build(self) -> Result<T, Throwable> {
        let input_type = self.input_type?;
        validate_fields(&input_type, &self.data)
            .map_err(|e| TenantUsageException::new(format!("Failed to build {} ({e})", input_type.name), Some(e)))?;
        InputBase::new(&self.context, input_type, self.data).map(T::from_base)
    }
}

/// The arguments of a connection field that say which page to return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paging {
    Forward { first: Option<i32>, after: Option<String> },
    Backward { last: Option<i32>, before: Option<String> },
    Multidirectional { first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String> },
}

/// The arguments of a field with a connection type that has arguments for pages.
pub trait ConnectionArguments: Arguments {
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
    /// The offset is negative if it depends on the number of items.
    fn to_offset_limit(&self, default_page_size: i32) -> Result<OffsetLimit, Throwable> {
        offset_limit(self.paging()?, None, default_page_size)
    }
    fn to_offset_limit_with_total(&self, total_count: i32, default_page_size: i32) -> Result<OffsetLimit, Throwable> {
        offset_limit(self.paging()?, Some(total_count), default_page_size)
    }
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

fn offset_limit(paging: Paging, total_count: Option<i32>, default_size: i32) -> Result<OffsetLimit, Throwable> {
    if let Some(total_count) = total_count.filter(|count| *count < 0) {
        let message = format!("totalCount must be non-negative, got: {total_count}");
        return Err(IllegalArgumentException(message).into());
    }
    match paging {
        Paging::Forward { first, after } => forward_offset_limit(first, after.as_deref(), default_size),
        Paging::Backward { last, before } => {
            backward_offset_limit(last, before.as_deref(), total_count, default_size)
        }
        Paging::Multidirectional { first, after, last, before } => {
            multidirectional_offset_limit(first, after.as_deref(), last, before.as_deref(), total_count, default_size)
        }
    }
}
