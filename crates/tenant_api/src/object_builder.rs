use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::schema::ExtendedType;
use viaduct_engine::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use viaduct_engine::api::engine_value::EngineValue;
use viaduct_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use viaduct_errors::exceptions::{handle_framework_errors, FrameworkException};
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::scalars::scalar_type;

use crate::context::Context;
use crate::object::{EngineObjectRef, Object, ObjectBase};
use crate::output_value::{usage_error, OutputValue};
use crate::support::overlay_engine_object_data::OverlayEngineObjectData;

/// Builds an object from some of its fields. The builders in the generated code wrap this.
///
/// [`put`](Self::put) reports no errors, to allow chained calls. [`build`](Self::build) gives the
/// first error.
pub struct ObjectBuilder<T> {
    context: Context,
    data: Result<EngineObjectDataBuilder, Throwable>,
    /// The object that this one is a changed copy of.
    base: Option<Arc<dyn EngineObjectData>>,
    marker: PhantomData<fn() -> T>,
}
impl<T: Object> ObjectBuilder<T> {
    pub fn new(context: &Context) -> Self {
        let data = context.object_type(T::NAME).map(EngineObjectDataBuilder::from);
        Self { context: context.clone(), data, base: None, marker: PhantomData }
    }
    /// Starts with the fields of an object. The building fails if the object is a reference.
    pub fn from_object(object: &T) -> Self {
        let mut builder = Self::new(object.base().context());
        let unresolved = |kind| Err(usage_error(format!("Cannot call to_builder() on an unresolved {kind}.")));
        match object.base().engine_object() {
            EngineObjectRef::Data(data) if data.as_sync().is_some() => builder.base = Some(data.clone()),
            EngineObjectRef::Data(_) => {
                builder.data = Err(FrameworkException::new("Expected resolved data", None).into());
            }
            EngineObjectRef::Node(_) => builder.data = unresolved("NodeReference"),
            EngineObjectRef::RootField(_) => builder.data = unresolved("RootFieldReference"),
        }
        builder
    }
    pub fn context(&self) -> &Context {
        &self.context
    }
    /// Sets a field. The value is checked against the schema.
    pub fn put(&mut self, field_name: &str, value: impl OutputValue) {
        self.put_alias(field_name, field_name, value);
    }
    /// Sets a selection of a field that can occur several times with different arguments.
    pub fn put_alias(&mut self, field_name: &str, alias: &str, value: impl OutputValue) {
        let context = self.context.clone();
        self.try_with(|data| {
            handle_framework_errors("ObjectBase.Builder.put failed", || {
                let ty = data.object_type().clone();
                let field = ty.fields.get(field_name);
                let field =
                    field.ok_or_else(|| usage_error(format!("Field {field_name} not found on type {}", ty.name)))?;
                let value = value.to_engine(&context)?;
                check_value(&context, field, &field.ty, &value)?;
                data.put(alias, value);
                Ok(())
            })
        });
    }
    pub(crate) fn fail(&mut self, error: Throwable) {
        self.try_with(|_| Err(error));
    }
    /// Does nothing after an earlier failure.
    fn try_with(&mut self, action: impl FnOnce(&mut EngineObjectDataBuilder) -> Result<(), Throwable>) {
        if let Err(error) = self.data.as_mut().map_or(Ok(()), action) {
            self.data = Err(error);
        }
    }
    pub fn build(self) -> Result<T, Throwable> {
        let overlay = self.data?.build();
        let data: Arc<dyn EngineObjectData> = match self.base {
            Some(base) => Arc::new(OverlayEngineObjectData::new(overlay, base)),
            None => overlay,
        };
        Ok(T::from_base(ObjectBase::new(self.context, EngineObjectRef::Data(data))))
    }
}

/// Fails if the value does not fit the type in the schema, which can differ from the one that the
/// code was generated from.
fn check_value(context: &Context, field: &FieldDefinition, ty: &Type, value: &EngineValue) -> Result<(), Throwable> {
    if value.is_null() {
        if ty.is_non_null() {
            return Err(usage_error(format!("Got null builder value for non-null type {ty} for field {}", field.name)));
        }
        return Ok(());
    }
    if ty.is_list() {
        let EngineValue::List(items) = value else {
            let name = &field.name;
            return Err(usage_error(format!("Got non-list builder value {value:?} for list type for field {name}")));
        };
        return items.iter().try_for_each(|item| check_value(context, field, ty.item_type(), item));
    }
    let type_name = ty.inner_named_type();
    match context.schema().schema().types.get(type_name) {
        Some(ExtendedType::Enum(definition)) => {
            let name = value.to_json();
            let name = name.as_ref().and_then(|name| name.as_str()).unwrap_or_default();
            if !definition.values.contains_key(name) {
                let message = format!("Invalid enum value '{name}' for type {type_name} for field {}", field.name);
                return Err(usage_error(message));
            }
            Ok(())
        }
        Some(ExtendedType::Scalar(_)) if type_name == "BackingData" => Ok(()),
        Some(ExtendedType::Scalar(_)) => {
            let is_valid = value.to_json().is_some_and(|value| scalar_type(type_name).parse_value(&value).is_ok());
            if !is_valid {
                let name = &field.name;
                return Err(usage_error(format!("Expected value of type {type_name} for field {name}, got {value:?}")));
            }
            Ok(())
        }
        _ => {
            let object = EngineObjectRef::from_value(value)?;
            let actual = object.object_type();
            if !is_possible_type(context, type_name, actual) {
                let actual = &actual.name;
                return Err(usage_error(format!(
                    "Expected object of type {type_name} for builder value, got {actual}"
                )));
            }
            Ok(())
        }
    }
}

fn is_possible_type(context: &Context, type_name: &str, actual: &GraphQLObjectType) -> bool {
    match context.schema().schema().types.get(type_name) {
        Some(ExtendedType::Union(union)) => union.members.iter().any(|member| member.name == actual.name),
        _ => actual.name == type_name || actual.implements_interfaces.iter().any(|it| it.name == type_name),
    }
}
