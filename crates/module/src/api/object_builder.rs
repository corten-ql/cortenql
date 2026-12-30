//! [`ObjectBuilder`]: what the generated builder of each object type wraps.
use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::schema::{EnumType, ExtendedType};
use cortenql_engine::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::resolved_engine_object_data::{EngineObjectDataBuilder, RenamedSelection};
use cortenql_errors::error::Error;
use cortenql_errors::types::{handle_framework_errors, FrameworkError};
use cortenql_graphql::scalars::scalar_type;

use crate::api::context::Context;
use crate::api::object::{EngineObjectRef, Object, ObjectBase};
use crate::api::output_value::{usage_error, OutputValue};
use crate::api::support::overlay_engine_object_data::OverlayEngineObjectData;

/// Builds an object from some of its fields. The builders in the generated code wrap this.
///
/// [`put`](Self::put) reports no errors, to allow chained calls. [`build`](Self::build) gives the
/// first error.
pub struct ObjectBuilder<T> {
    /// The context that the values are converted with.
    pub context: Context,
    data: Result<EngineObjectDataBuilder, Error>,
    /// The object that this one is a changed copy of.
    base: Option<Arc<dyn EngineObjectData>>,
    marker: PhantomData<fn() -> T>,
}
impl<T: Object> ObjectBuilder<T> {
    /// A builder without fields. [`build`](Self::build) fails if the schema has no object type `T`.
    pub fn new(context: &Context) -> Self {
        let data = context.object_type(T::NAME).map(EngineObjectDataBuilder::from);
        Self { context: context.clone(), data, base: None, marker: PhantomData }
    }
    /// Starts with the fields of an object. The building fails if the object is a reference.
    pub fn from_object(object: &T) -> Self {
        let mut builder = Self::new(&object.base().context);
        let unresolved = |kind| Err(usage_error(format!("Cannot call to_builder() on an unresolved {kind}.")));
        match &object.base().object {
            EngineObjectRef::Data(data) if data.as_sync().is_some() => builder.base = Some(data.clone()),
            EngineObjectRef::Data(_) => {
                builder.data = Err(FrameworkError::new("Expected resolved data", None).into());
            }
            EngineObjectRef::Node(_) => builder.data = unresolved("NodeReference"),
            EngineObjectRef::RootField(_) => builder.data = unresolved("RootFieldReference"),
        }
        builder
    }
    /// Sets a field. The value is checked against the schema.
    pub fn put(&mut self, field_name: &str, value: impl OutputValue) {
        self.put_alias(field_name, field_name, value);
    }
    /// Sets a selection of a field that can occur several times with different arguments.
    ///
    /// The alias cannot be the name of another field of the type. If a resolver returned the object, that field would
    /// have this value.
    pub fn put_alias(&mut self, field_name: &str, alias: &str, value: impl OutputValue) {
        // Only the first failure is reported.
        let Ok(data) = &mut self.data else { return };
        let result = handle_framework_errors("ObjectBase.Builder.put failed", || {
            put_checked(&self.context, data, field_name, alias, value)
        });
        if let Err(error) = result {
            self.data = Err(error);
        }
    }
    /// Makes [`build`](Self::build) fail with this error, unless there was an earlier one.
    pub(crate) fn fail(&mut self, error: Error) {
        if self.data.is_ok() {
            self.data = Err(error);
        }
    }
    /// The object with the fields that were set, over those of the object it was copied from, if any.
    ///
    /// Fails with the first error of the builder: an unknown field, or a value that does not fit the type of its
    /// field in the schema. Does not check that all fields are set; reading one that is not set fails later.
    pub fn build(self) -> Result<T, Error> {
        let overlay = self.data?.into_object();
        let data: Arc<dyn EngineObjectData> = match self.base {
            Some(base) => Arc::new(OverlayEngineObjectData::new(overlay, base)?),
            None => overlay,
        };
        Ok(T::from_base(ObjectBase::new(self.context, EngineObjectRef::Data(data))))
    }
}

/// Sets a selection, after the checks that the type has the field, that the alias is not another field, and that the value
/// fits the type of the field.
fn put_checked(
    context: &Context,
    data: &mut EngineObjectDataBuilder,
    field_name: &str,
    alias: &str,
    value: impl OutputValue,
) -> Result<(), Error> {
    let object_type = &data.object_type;
    let type_name = &object_type.name;
    let Some(field) = object_type.fields.get(field_name) else {
        return Err(usage_error(format!("Field {field_name} not found on type {type_name}")));
    };
    if alias != field_name && object_type.fields.contains_key(alias) {
        return Err(usage_error(format!(
            "{alias} cannot be an alias of {field_name}, because {type_name} has a field with that name"
        )));
    }
    let value = value.to_engine(context)?;
    check_value(context, field, &field.ty, &value)?;

    if alias == field_name {
        data.put(alias, value);
    } else {
        let selection = RenamedSelection { field_name: field_name.to_owned(), arguments: None };
        data.put_selection(alias, selection, value);
    }
    Ok(())
}

/// Fails if the value does not fit the type in the schema, which can differ from the one that the
/// code was generated from.
fn check_value(
    context: &Context,
    field: &FieldDefinition,
    graphql_type: &Type,
    value: &EngineValue,
) -> Result<(), Error> {
    if value.is_null() {
        if graphql_type.is_non_null() {
            return Err(usage_error(format!(
                "Got null builder value for non-null type {graphql_type} for field {}",
                field.name
            )));
        }
        return Ok(());
    }
    if graphql_type.is_list() {
        let EngineValue::List(items) = value else {
            let name = &field.name;
            return Err(usage_error(format!("Got non-list builder value {value:?} for list type for field {name}")));
        };
        return items.iter().try_for_each(|item| check_value(context, field, graphql_type.item_type(), item));
    }
    let type_name = graphql_type.inner_named_type();
    match context.schema().schema().types.get(type_name) {
        Some(ExtendedType::Enum(definition)) => check_enum_value(definition, field, value),
        Some(ExtendedType::Scalar(_)) if type_name == "BackingData" => Ok(()),
        Some(ExtendedType::Scalar(_)) => check_scalar_value(type_name, field, value),
        _ => check_object_value(context, type_name, value),
    }
}

/// Fails if the enum does not have the value.
fn check_enum_value(definition: &EnumType, field: &FieldDefinition, value: &EngineValue) -> Result<(), Error> {
    let json = value.to_json();
    let name = json.as_ref().and_then(|json| json.as_str()).unwrap_or_default();
    if !definition.values.contains_key(name) {
        let (type_name, field_name) = (&definition.name, &field.name);
        return Err(usage_error(format!("Invalid enum value '{name}' for type {type_name} for field {field_name}")));
    }
    Ok(())
}

/// Fails if the scalar type does not accept the value.
fn check_scalar_value(type_name: &str, field: &FieldDefinition, value: &EngineValue) -> Result<(), Error> {
    let scalar = scalar_type(type_name);
    let is_accepted = |json: &serde_json::Value| scalar.keeps(json) || scalar.parse_value(json).is_ok();
    let is_valid = match value {
        // The same as below, without a copy.
        EngineValue::Scalar(json) => is_accepted(json),
        value => value.to_json().is_some_and(|json| is_accepted(&json)),
    };
    if !is_valid {
        let name = &field.name;
        return Err(usage_error(format!("Expected value of type {type_name} for field {name}, got {value:?}")));
    }
    Ok(())
}

/// Fails if the value is not an object, or one of a type that the field cannot have.
fn check_object_value(context: &Context, type_name: &str, value: &EngineValue) -> Result<(), Error> {
    let object = EngineObjectRef::from_value(value)?;
    let actual = object.object_type();
    if !is_possible_type(context, type_name, actual) {
        let actual = &actual.name;
        return Err(usage_error(format!("Expected object of type {type_name} for builder value, got {actual}")));
    }
    Ok(())
}

/// Whether objects of type `actual` can be values of the type `type_name`: the same type, or a member of the
/// union, or a type that implements the interface.
fn is_possible_type(context: &Context, type_name: &str, actual: &GraphQLObjectType) -> bool {
    match context.schema().schema().types.get(type_name) {
        Some(ExtendedType::Union(union)) => union.members.iter().any(|member| member.name == actual.name),
        _ => actual.name == type_name || actual.implements_interfaces.iter().any(|it| it.name == type_name),
    }
}
