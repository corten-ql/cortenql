//! Objects and inputs as JSON, for example to keep them in a cache.
//!
//! The JSON of an object has the fields that were set, and a `__typename`. Reading it ignores
//! unknown keys. An interface or union type needs the `__typename` to be read.
use std::sync::Arc;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::schema::{EnumType, ExtendedType, InputObjectType};
use apollo_compiler::Name;
use cortenql_engine::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use cortenql_engine::api::engine_selection_set::EngineSelectionSet;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_engine::api::JsonMap;
use cortenql_errors::exceptions::{handle_framework_errors, UsageException};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::scalars::scalar_type;
use serde_json::Value;

use crate::api::context::Context;
use crate::api::input::{from_data, InputObject};
use crate::api::output_value::{null_for_non_null, usage_error, OutputValue};
use crate::api::reflect::{CompositeOutput, GraphQLType};
use crate::api::selection_set::SelectionSet;
use crate::api::support::input_data_validator::validate_fields;

const TYPENAME: &str = "__typename";

/// The type name of a composite type never has characters that a name cannot have.
fn type_of<T: GraphQLType>() -> Type {
    Type::Named(Name::new_static_unchecked(T::NAME))
}

/// Reads an object, interface or union type from JSON whose keys are the names of fields.
///
/// Fails with a `UsageException` if a value does not fit its type in the schema, or if the type is
/// abstract and the JSON does not say which object type it is.
pub fn object_from_json<T: CompositeOutput + OutputValue>(context: &Context, json: &Value) -> Result<T, Throwable> {
    read_object(context, json, None)
}
/// Reads only what is selected. The keys are the aliases of the selections.
pub fn selected_object_from_json<T: CompositeOutput + OutputValue>(
    context: &Context,
    json: &Value,
    selections: &SelectionSet<T>,
) -> Result<T, Throwable> {
    read_object(context, json, Some(selections.single()?))
}
/// Turns the JSON into a value of the engine, following `selections` if there are any, and wraps it as `T`.
fn read_object<T: CompositeOutput + OutputValue>(
    context: &Context,
    json: &Value,
    selections: Option<&dyn EngineSelectionSet>,
) -> Result<T, Throwable> {
    handle_framework_errors("Error in object_from_json", || {
        let ty = type_of::<T>().non_null();
        let value = Mapper { context }.engine_value(&ty, json, selections)?;
        T::read(context, &ty, &value)
    })
}

/// Fails for a reference, since its fields are not known.
pub fn object_to_json<T: CompositeOutput + OutputValue>(context: &Context, object: T) -> Result<Value, Throwable> {
    write_object(context, object, None)
}
/// Writes only what is selected. The object must have the values under the aliases of the selections.
pub fn selected_object_to_json<T: CompositeOutput + OutputValue>(
    context: &Context,
    object: T,
    selections: &SelectionSet<T>,
) -> Result<Value, Throwable> {
    write_object(context, object, Some(selections.single()?))
}
/// Turns the object into JSON, limited to `selections` if there are any.
fn write_object<T: CompositeOutput + OutputValue>(
    context: &Context,
    object: T,
    selections: Option<&dyn EngineSelectionSet>,
) -> Result<Value, Throwable> {
    handle_framework_errors("Error in object_to_json", || {
        let value = object.to_engine(context)?;
        Mapper { context }.json(&type_of::<T>().non_null(), &value, selections)
    })
}

/// Missing fields with a default value stay missing. Fails if another required field is missing, also in nested inputs.
pub fn input_from_json<T: InputObject>(context: &Context, json: &Value) -> Result<T, Throwable> {
    handle_framework_errors("Error in input_from_json", || {
        let input_type = T::input_type(context.schema())?;
        from_data(context, &Mapper { context }.input_data(&input_type, json)?)
    })
}
/// Writes an input object as JSON with the fields that were given and a `__typename`, also in nested inputs.
pub fn input_to_json<T: InputObject>(context: &Context, input: &T) -> Result<Value, Throwable> {
    handle_framework_errors("Error in input_to_json", || {
        let input_type = T::input_type(context.schema())?;
        Mapper { context }.input_json(&input_type, input.base().data())
    })
}

/// The error for a value that does not fit its type.
fn wrong_value(ty: &dyn std::fmt::Display, value: &dyn std::fmt::Debug) -> Throwable {
    usage_error(format!("Got value {value:?} for type {ty}"))
}
fn as_object<'a>(ty: &Name, json: &'a Value) -> Result<&'a JsonMap, Throwable> {
    json.as_object().ok_or_else(|| wrong_value(ty, json))
}
fn check_enum(definition: &EnumType, value: &Value) -> Result<(), Throwable> {
    let is_valid = value.as_str().is_some_and(|name| definition.values.contains_key(name));
    if is_valid {
        Ok(())
    } else {
        Err(wrong_value(&definition.name, value))
    }
}

/// Converts between JSON and the values of the engine, with the types of the schema.
struct Mapper<'a> {
    context: &'a Context,
}
impl Mapper<'_> {
    fn type_named(&self, name: &str) -> Result<&ExtendedType, Throwable> {
        let ty = self.context.schema().schema().types.get(name);
        ty.ok_or_else(|| usage_error(format!("Unknown type: {name}")))
    }
    /// The object type that a value of an object, interface or union type has.
    fn concrete_type(&self, ty: &ExtendedType, type_name: Option<&str>) -> Result<&GraphQLObjectType, Throwable> {
        if let ExtendedType::Object(object) = ty {
            if let Some(name) = type_name.filter(|name| *name != object.name.as_str()) {
                return Err(usage_error(format!("Got an object of type {name} for type {}", object.name)));
            }
            // Not the same reference, since this one lives longer.
            return Ok(self.context.schema().schema().get_object(&object.name).expect("is in the schema"));
        }
        let name = type_name
            .ok_or_else(|| usage_error(format!("Cannot resolve concrete type for abstract type {}", ty.name())))?;
        let possible = self.context.schema().rels().possible_object_types(ty.name())?;
        if !possible.iter().any(|object| object.as_str() == name) {
            return Err(usage_error(format!("{name} is not a possible type of {}", ty.name())));
        }
        self.context.schema().schema().get_object(name).ok_or_else(|| usage_error(format!("Unknown type: {name}")))
    }

    /// The value of the engine for JSON of type `ty`. Scalars are parsed and enums are checked.
    fn engine_value(
        &self,
        ty: &Type,
        json: &Value,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<EngineValue, Throwable> {
        if json.is_null() {
            // `object_to_json` writes null for backing data, which only its module understands.
            let is_allowed = !ty.is_non_null() || ty.inner_named_type() == "BackingData" && !ty.is_list();
            return if is_allowed { Ok(EngineValue::Null) } else { Err(null_for_non_null(ty)) };
        }
        if ty.is_list() {
            let items = json.as_array().ok_or_else(|| wrong_value(ty, json))?;
            let items = items.iter().map(|item| self.engine_value(ty.item_type(), item, selections));
            return Ok(items.collect::<Result<Vec<_>, _>>()?.into());
        }
        let name = ty.inner_named_type();
        match self.type_named(name)? {
            // Only its module understands the value.
            ExtendedType::Scalar(_) if name == "BackingData" => Ok(EngineValue::Null),
            ExtendedType::Scalar(_) => Ok(scalar_type(name).parse_value(json)?.into()),
            ExtendedType::Enum(definition) => check_enum(definition, json).map(|()| json.clone().into()),
            ExtendedType::InputObject(_) => Err(wrong_value(ty, json)),
            composite => {
                let json = as_object(name, json)?;
                let object = self.concrete_type(composite, json.get(TYPENAME).and_then(Value::as_str))?;
                let selections = Keys::new(object, selections)?;
                let mut builder = EngineObjectDataBuilder::from(object.clone());
                for (key, value) in json {
                    if let Some((field, selections)) = selections.field(key)? {
                        builder.put(key.as_str(), self.engine_value(&field, value, selections.as_deref())?);
                    }
                }
                Ok(builder.into_object().into())
            }
        }
    }

    /// The JSON for a value of the engine of type `ty`. Objects must already be resolved.
    fn json(
        &self,
        ty: &Type,
        value: &EngineValue,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<Value, Throwable> {
        if value.is_null() {
            return if ty.is_non_null() { Err(null_for_non_null(ty)) } else { Ok(Value::Null) };
        }
        if ty.is_list() {
            let EngineValue::List(items) = value else { return Err(wrong_value(ty, value)) };
            return items.iter().map(|item| self.json(ty.item_type(), item, selections)).collect();
        }
        let name = ty.inner_named_type();
        match self.type_named(name)? {
            ExtendedType::Scalar(_) if name == "BackingData" => Ok(Value::Null),
            ExtendedType::Scalar(_) => value.to_json().ok_or_else(|| wrong_value(ty, value)),
            ExtendedType::Enum(definition) => {
                let value = value.to_json().ok_or_else(|| wrong_value(ty, value))?;
                check_enum(definition, &value)?;
                Ok(value)
            }
            ExtendedType::InputObject(_) => Err(wrong_value(ty, value)),
            composite => {
                let data = match value {
                    EngineValue::Object(data) => data.as_sync(),
                    _ => None,
                };
                let data = data.ok_or_else(|| {
                    usage_error(format!("Only an object that was resolved can become JSON, but got {value:?}"))
                })?;
                let object = self.concrete_type(composite, Some(&data.object_type().name))?;
                self.object_json(data, Keys::new(object, selections)?).map(Value::Object)
            }
        }
    }
    fn object_json(&self, data: &dyn SyncEngineObjectData, selections: Keys) -> Result<JsonMap, Throwable> {
        let mut result = JsonMap::new();
        for key in data.get_selections()? {
            if let Some((field, selections)) = selections.field(&key)? {
                let value = self.json(&field, &data.get(&key)?, selections.as_deref())?;
                result.insert(key, value);
            }
        }
        result.insert(TYPENAME.into(), selections.object.name.as_str().into());
        Ok(result)
    }

    fn input_data(&self, ty: &InputObjectType, json: &Value) -> Result<JsonMap, Throwable> {
        let mut data = JsonMap::new();
        let json = as_object(&ty.name, json)?;
        if let Some(name) = json.get(TYPENAME).filter(|name| *name != ty.name.as_str()) {
            return Err(usage_error(format!("Got an input of type {name} for type {}", ty.name)));
        }
        for (key, value) in json {
            if let Some(field) = ty.fields.get(key.as_str()) {
                data.insert(key.clone(), self.input_value(&field.ty, value, false)?);
            }
        }
        Ok(data)
    }
    fn input_json(&self, ty: &InputObjectType, data: &JsonMap) -> Result<Value, Throwable> {
        let mut json = JsonMap::new();
        for (key, value) in data {
            let field = ty.fields.get(key.as_str());
            let field = field.ok_or_else(|| usage_error(format!("Field {key} not found on type {}", ty.name)))?;
            json.insert(key.clone(), self.input_value(&field.ty, value, true)?);
        }
        json.insert(TYPENAME.into(), ty.name.as_str().into());
        Ok(json.into())
    }
    /// The internal form of inputs is also JSON, without the type names.
    fn input_value(&self, ty: &Type, value: &Value, is_writing: bool) -> Result<Value, Throwable> {
        if value.is_null() {
            return if ty.is_non_null() { Err(null_for_non_null(ty)) } else { Ok(Value::Null) };
        }
        if ty.is_list() {
            let items = value.as_array().ok_or_else(|| wrong_value(ty, value))?;
            return items.iter().map(|item| self.input_value(ty.item_type(), item, is_writing)).collect();
        }
        let name = ty.inner_named_type();
        match self.type_named(name)? {
            ExtendedType::Scalar(_) if is_writing => Ok(value.clone()),
            ExtendedType::Scalar(_) => scalar_type(name).parse_value(value),
            ExtendedType::Enum(definition) => check_enum(definition, value).map(|()| value.clone()),
            ExtendedType::InputObject(input) if is_writing => self.input_json(input, as_object(name, value)?),
            ExtendedType::InputObject(input) => {
                let data = self.input_data(input, value)?;
                validate_fields(input, &data)
                    .map_err(|e| UsageException::new(format!("Got an invalid {name} ({e})"), Some(e)))?;
                Ok(Value::Object(data))
            }
            _ => Err(wrong_value(ty, value)),
        }
    }
}

/// Which keys an object has: the names of its fields, or the aliases of selections.
struct Keys<'a> {
    object: &'a GraphQLObjectType,
    selections: Option<Arc<dyn EngineSelectionSet>>,
}
type Field = (Type, Option<Arc<dyn EngineSelectionSet>>);
impl<'a> Keys<'a> {
    fn new(object: &'a GraphQLObjectType, selections: Option<&dyn EngineSelectionSet>) -> Result<Self, Throwable> {
        let selections = selections.map(|it| it.selection_set_for_type(&object.name)).transpose()?;
        Ok(Self { object, selections })
    }
    /// `None` if there is no such field or selection.
    fn field(&self, key: &str) -> Result<Option<Field>, Throwable> {
        let type_of = |name: &str| {
            if name == TYPENAME {
                return Some(Type::Named(Name::new_static_unchecked("String")).non_null());
            }
            self.object.fields.get(name).map(|field: &_| FieldDefinition::clone(field).ty)
        };
        let Some(selections) = &self.selections else { return Ok(type_of(key).map(|ty| (ty, None))) };
        let traversable = selections.traversable_selections();
        // Selections of other types that the object could have had.
        let mut matching = selections.selections().into_iter().filter(|it| it.selection_name == key);
        let Some(ty) = matching.find_map(|it| type_of(&it.field_name)) else { return Ok(None) };
        let has_selections = traversable.iter().any(|it| it.selection_name == key);
        // Everything that is selected below the key counts, also if a part of it is on an interface of the object.
        let inner = has_selections.then(|| selections.selection_set_for_selection(&self.object.name, key));
        Ok(Some((ty, inner.transpose()?)))
    }
}
