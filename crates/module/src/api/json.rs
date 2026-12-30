//! Objects and inputs as JSON, for example to keep them in a cache.
//!
//! The JSON of an object has the fields that were set, and a `__typename`. Reading it ignores
//! unknown keys. An interface or union type needs the `__typename` to be read.
//!
//! The name of a field says nothing about its arguments. So without selections, a value in JSON is the one for the
//! default arguments, and a value for others cannot be written.
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::{EnumType, ExtendedType, InputObjectType};
use apollo_compiler::Name;
use cortenql_engine::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use cortenql_engine::api::engine_selection_set::{EngineSelection, EngineSelectionSet};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::resolved_engine_object_data::{EngineObjectDataBuilder, RenamedSelection};
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::Error;
use cortenql_errors::types::{handle_framework_errors, UsageError};
use cortenql_errors::unset_field::UnsetFieldError;
use cortenql_graphql::scalars::scalar_type;
use cortenql_graphql::values_resolver::argument_values;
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
/// Fails with a `UsageError` if a value does not fit its type in the schema, or if the type is
/// abstract and the JSON does not say which object type it is.
pub fn object_from_json<T: CompositeOutput + OutputValue>(context: &Context, json: &Value) -> Result<T, Error> {
    read_object(context, json, None)
}
/// Reads only what is selected. The keys are the aliases of the selections.
pub fn selected_object_from_json<T: CompositeOutput + OutputValue>(
    context: &Context,
    json: &Value,
    selections: &SelectionSet<T>,
) -> Result<T, Error> {
    read_object(context, json, Some(selections.single()?))
}
/// Turns the JSON into a value of the engine, following `selections` if there are any, and wraps it as `T`.
fn read_object<T: CompositeOutput + OutputValue>(
    context: &Context,
    json: &Value,
    selections: Option<&dyn EngineSelectionSet>,
) -> Result<T, Error> {
    handle_framework_errors("Error in object_from_json", || {
        let graphql_type = type_of::<T>().non_null();
        let value = Mapper { context }.read_value(&graphql_type, json, selections)?;
        T::read(context, &graphql_type, &value)
    })
}

/// Fails for a reference, since its fields are not known. Also fails if a field was selected with an alias, or with
/// other arguments than the default ones, because the JSON could not say so.
pub fn object_to_json<T: CompositeOutput + OutputValue>(context: &Context, object: T) -> Result<Value, Error> {
    write_object(context, object, None)
}
/// Writes only what is selected. The object must have the values under the aliases of the selections.
pub fn selected_object_to_json<T: CompositeOutput + OutputValue>(
    context: &Context,
    object: T,
    selections: &SelectionSet<T>,
) -> Result<Value, Error> {
    write_object(context, object, Some(selections.single()?))
}
/// Turns the object into JSON, limited to `selections` if there are any.
fn write_object<T: CompositeOutput + OutputValue>(
    context: &Context,
    object: T,
    selections: Option<&dyn EngineSelectionSet>,
) -> Result<Value, Error> {
    handle_framework_errors("Error in object_to_json", || {
        let value = object.to_engine(context)?;
        Mapper { context }.write_value(&type_of::<T>().non_null(), &value, selections)
    })
}

/// Missing fields with a default value stay missing. Fails if another required field is missing, also in nested inputs.
pub fn input_from_json<T: InputObject>(context: &Context, json: &Value) -> Result<T, Error> {
    handle_framework_errors("Error in input_from_json", || {
        let input_type = T::input_type(context.schema())?;
        from_data(context, Mapper { context }.read_input(&input_type, json)?)
    })
}
/// Writes an input object as JSON with the fields that were given and a `__typename`, also in nested inputs.
pub fn input_to_json<T: InputObject>(context: &Context, input: &T) -> Result<Value, Error> {
    handle_framework_errors("Error in input_to_json", || {
        let input_type = T::input_type(context.schema())?;
        Mapper { context }.write_input(&input_type, &input.base().data)
    })
}

/// The error for a value that does not fit its type.
fn wrong_value(graphql_type: &dyn std::fmt::Display, value: &dyn std::fmt::Debug) -> Error {
    usage_error(format!("Got value {value:?} for type {graphql_type}"))
}
/// Whether an object can have null for this type here. JSON always has null for backing data, which only its module
/// understands. So an object that was read from JSON has it too, and can be written again.
fn can_be_null(graphql_type: &Type) -> bool {
    !graphql_type.is_non_null() || graphql_type.inner_named_type() == "BackingData" && !graphql_type.is_list()
}
fn as_object<'a>(type_name: &Name, json: &'a Value) -> Result<&'a JsonMap, Error> {
    json.as_object().ok_or_else(|| wrong_value(type_name, json))
}
fn check_enum(definition: &EnumType, value: &Value) -> Result<(), Error> {
    let is_valid = value.as_str().is_some_and(|name| definition.values.contains_key(name));
    if is_valid {
        Ok(())
    } else {
        Err(wrong_value(&definition.name, value))
    }
}

/// Fails if `__typename` is the alias of another field. In JSON it is the type of the object.
fn check_typename_is_no_alias(selections: &[EngineSelection]) -> Result<(), Error> {
    for selection in selections {
        if selection.selection_name == TYPENAME && selection.field_name != TYPENAME {
            return Err(usage_error(format!(
                "`{TYPENAME}` cannot be an alias of `{}`, because it is the type of the object in JSON",
                selection.field_name
            )));
        }
    }
    Ok(())
}

/// Converts between JSON and the values of the engine, with the types of the schema.
struct Mapper<'a> {
    context: &'a Context,
}
impl Mapper<'_> {
    fn type_named(&self, name: &str) -> Result<&ExtendedType, Error> {
        let type_definition = self.context.schema().schema().types.get(name);
        type_definition.ok_or_else(|| usage_error(format!("Unknown type: {name}")))
    }
    /// The object type that a value of an object, interface or union type has.
    fn concrete_type(
        &self,
        type_definition: &ExtendedType,
        type_name: Option<&str>,
    ) -> Result<&GraphQLObjectType, Error> {
        if let ExtendedType::Object(object) = type_definition {
            if let Some(name) = type_name.filter(|name| *name != object.name.as_str()) {
                return Err(usage_error(format!("Got an object of type {name} for type {}", object.name)));
            }
            // Not the same reference, since this one lives longer.
            return Ok(self.context.schema().schema().get_object(&object.name).expect("is in the schema"));
        }
        let name = type_name.ok_or_else(|| {
            usage_error(format!("Cannot resolve concrete type for abstract type {}", type_definition.name()))
        })?;
        let possible = self.context.schema().rels().possible_object_types(type_definition.name())?;
        if !possible.iter().any(|object| object.as_str() == name) {
            return Err(usage_error(format!("{name} is not a possible type of {}", type_definition.name())));
        }
        self.context.schema().schema().get_object(name).ok_or_else(|| usage_error(format!("Unknown type: {name}")))
    }

    /// The value of the engine for JSON of type `graphql_type`. Scalars are parsed and enums are checked.
    fn read_value(
        &self,
        graphql_type: &Type,
        json: &Value,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<EngineValue, Error> {
        if json.is_null() {
            return if can_be_null(graphql_type) {
                Ok(EngineValue::Null)
            } else {
                Err(null_for_non_null(graphql_type))
            };
        }
        if graphql_type.is_list() {
            let items = json.as_array().ok_or_else(|| wrong_value(graphql_type, json))?;
            let items = items.iter().map(|item| self.read_value(graphql_type.item_type(), item, selections));
            return Ok(items.collect::<Result<Vec<_>, _>>()?.into());
        }
        let name = graphql_type.inner_named_type();
        match self.type_named(name)? {
            // Only its module understands the value.
            ExtendedType::Scalar(_) if name == "BackingData" => Ok(EngineValue::Null),
            ExtendedType::Scalar(_) => Ok(scalar_type(name).parse_value(json)?.into()),
            ExtendedType::Enum(definition) => check_enum(definition, json).map(|()| json.clone().into()),
            ExtendedType::InputObject(_) => Err(wrong_value(graphql_type, json)),
            composite => self.read_fields(composite, json, selections),
        }
    }

    /// Reads the fields of an object. `type_definition` is its type, or an interface or a union that it belongs to.
    fn read_fields(
        &self,
        type_definition: &ExtendedType,
        json: &Value,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<EngineValue, Error> {
        let json = as_object(type_definition.name(), json)?;
        let type_name = json.get(TYPENAME).and_then(Value::as_str);
        let object = self.concrete_type(type_definition, type_name)?;
        let keys = Keys::new(self.context, object, selections)?;

        let mut builder = EngineObjectDataBuilder::from(object.clone());
        for (key, value) in json {
            let Some(field) = keys.field(key)? else { continue };
            // Without its arguments, the field fails where it is executed.
            let Some(arguments) = field.arguments else { continue };
            let value = self.read_value(&field.field_type, value, field.below.as_deref())?;
            if field.name == *key && field.fits_all_arguments {
                builder.put(key.as_str(), value);
            } else {
                let selection = RenamedSelection { field_name: field.name.clone(), arguments: Some(arguments) };
                builder.put_selection(key, selection, value);
            }
        }
        Ok(builder.into_object().into())
    }

    /// The JSON for a value of the engine of type `graphql_type`. Objects must already be resolved.
    fn write_value(
        &self,
        graphql_type: &Type,
        value: &EngineValue,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<Value, Error> {
        if value.is_null() {
            return if can_be_null(graphql_type) { Ok(Value::Null) } else { Err(null_for_non_null(graphql_type)) };
        }
        if graphql_type.is_list() {
            let EngineValue::List(items) = value else { return Err(wrong_value(graphql_type, value)) };
            return items.iter().map(|item| self.write_value(graphql_type.item_type(), item, selections)).collect();
        }
        let name = graphql_type.inner_named_type();
        match self.type_named(name)? {
            ExtendedType::Scalar(_) if name == "BackingData" => Ok(Value::Null),
            ExtendedType::Scalar(_) => value.to_json().ok_or_else(|| wrong_value(graphql_type, value)),
            ExtendedType::Enum(definition) => {
                let value = value.to_json().ok_or_else(|| wrong_value(graphql_type, value))?;
                check_enum(definition, &value)?;
                Ok(value)
            }
            ExtendedType::InputObject(_) => Err(wrong_value(graphql_type, value)),
            composite => self.write_fields(composite, value, selections),
        }
    }

    /// Writes the fields of an object, with its `__typename`. `type_definition` is its type, or an interface or a union
    /// that it belongs to.
    fn write_fields(
        &self,
        type_definition: &ExtendedType,
        value: &EngineValue,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<Value, Error> {
        let data = match value {
            EngineValue::Object(data) => data.as_sync(),
            _ => None,
        };
        let Some(data) = data else {
            return Err(usage_error(format!("Only an object that was resolved can become JSON, but got {value:?}")));
        };
        let object = self.concrete_type(type_definition, Some(&data.object_type().name))?;
        let keys = Keys::new(self.context, object, selections)?;
        let mut json = match &keys.selected {
            Some(selected) => self.write_selected_fields(data, &keys, selected)?,
            None => self.write_all_fields(data, &keys)?,
        };
        json.insert(TYPENAME.into(), object.name.as_str().into());
        Ok(Value::Object(json))
    }

    /// Writes every field that the object has. Fails if a field was selected with an alias or with arguments: the JSON
    /// has only the name of the field, so a reader would take the value for that of the field without arguments.
    fn write_all_fields(&self, data: &dyn SyncEngineObjectData, keys: &Keys) -> Result<JsonMap, Error> {
        let type_name = &keys.object.name;
        let mut json = JsonMap::new();
        for key in data.selections()? {
            let field = keys.field(&key)?.filter(|_| !data.is_other_field(&key, &key));
            let Some(field) = field else {
                return Err(usage_error(format!(
                    "`{key}` of the {type_name} is an alias. Select its fields without aliases to write all of them, or \
                     use selected_object_to_json"
                )));
            };
            // The type is known without a value for it in the object, and nobody sets one.
            if field.name == TYPENAME {
                json.insert(key, type_name.as_str().into());
                continue;
            }
            let default_arguments = field.arguments.as_ref();
            let has_default_arguments =
                default_arguments.is_some_and(|arguments| data.is_selection_of(&key, &key, arguments));
            if !has_default_arguments {
                return Err(usage_error(format!(
                    "`{key}` of the {type_name} was selected with arguments, which its JSON cannot say. Use \
                     selected_object_to_json"
                )));
            }
            let value = data.get(&key)?;
            json.insert(key, self.write_value(&field.field_type, &value, None)?);
        }
        Ok(json)
    }

    /// Writes the selected fields, by the aliases of the selections. Leaves out those that the object does not have.
    fn write_selected_fields(
        &self,
        data: &dyn SyncEngineObjectData,
        keys: &Keys,
        selected: &Selected,
    ) -> Result<JsonMap, Error> {
        let mut json = JsonMap::new();
        for key in selected.fields.keys() {
            let Some(field) = keys.field(key)? else { continue };
            // The type is known without a value for it in the object, and nobody sets one.
            if field.name == TYPENAME {
                json.insert(key.clone(), keys.object.name.as_str().into());
                continue;
            }
            let Some(arguments) = field.arguments else { continue };
            // By field, because the object can have other names than the selections. One of them can even be the
            // name of another field.
            let value = match data.get_field(&field.name, &arguments, key) {
                Ok(Some(value)) => value,
                Ok(None) => continue,
                Err(error) if error.is::<UnsetFieldError>() => continue,
                Err(error) => return Err(error),
            };
            json.insert(key.clone(), self.write_value(&field.field_type, &value, field.below.as_deref())?);
        }
        Ok(json)
    }

    /// Reads the fields of an input object. Unknown keys are ignored.
    fn read_input(&self, input_type: &InputObjectType, json: &Value) -> Result<JsonMap, Error> {
        let mut data = JsonMap::new();
        let json = as_object(&input_type.name, json)?;
        if let Some(name) = json.get(TYPENAME).filter(|name| *name != input_type.name.as_str()) {
            return Err(usage_error(format!("Got an input of type {name} for type {}", input_type.name)));
        }
        for (key, value) in json {
            if let Some(field) = input_type.fields.get(key.as_str()) {
                data.insert(key.clone(), self.read_input_value(&field.ty, value)?);
            }
        }
        Ok(data)
    }
    /// Writes the fields of an input object, with its `__typename`.
    fn write_input(&self, input_type: &InputObjectType, data: &JsonMap) -> Result<Value, Error> {
        let mut json = JsonMap::new();
        for (key, value) in data {
            let field = input_type.fields.get(key.as_str());
            let field =
                field.ok_or_else(|| usage_error(format!("Field {key} not found on type {}", input_type.name)))?;
            json.insert(key.clone(), self.write_input_value(&field.ty, value)?);
        }
        json.insert(TYPENAME.into(), input_type.name.as_str().into());
        Ok(json.into())
    }
    /// Reads the value of an input field. The internal form of inputs is also JSON, without the type names.
    fn read_input_value(&self, graphql_type: &Type, json: &Value) -> Result<Value, Error> {
        if json.is_null() {
            return if graphql_type.is_non_null() { Err(null_for_non_null(graphql_type)) } else { Ok(Value::Null) };
        }
        if graphql_type.is_list() {
            let items = json.as_array().ok_or_else(|| wrong_value(graphql_type, json))?;
            return items.iter().map(|item| self.read_input_value(graphql_type.item_type(), item)).collect();
        }
        let name = graphql_type.inner_named_type();
        match self.type_named(name)? {
            ExtendedType::Scalar(_) => scalar_type(name).parse_value(json),
            ExtendedType::Enum(definition) => check_enum(definition, json).map(|()| json.clone()),
            ExtendedType::InputObject(input) => {
                let data = self.read_input(input, json)?;
                validate_fields(input, &data)
                    .map_err(|e| UsageError::new(format!("Got an invalid {name} ({})", e.client_message()), Some(e)))?;
                Ok(Value::Object(data))
            }
            _ => Err(wrong_value(graphql_type, json)),
        }
    }

    /// Writes the value of an input field from its internal form.
    fn write_input_value(&self, graphql_type: &Type, value: &Value) -> Result<Value, Error> {
        if value.is_null() {
            return if graphql_type.is_non_null() { Err(null_for_non_null(graphql_type)) } else { Ok(Value::Null) };
        }
        if graphql_type.is_list() {
            let items = value.as_array().ok_or_else(|| wrong_value(graphql_type, value))?;
            return items.iter().map(|item| self.write_input_value(graphql_type.item_type(), item)).collect();
        }
        let name = graphql_type.inner_named_type();
        match self.type_named(name)? {
            ExtendedType::Scalar(_) => Ok(value.clone()),
            ExtendedType::Enum(definition) => check_enum(definition, value).map(|()| value.clone()),
            ExtendedType::InputObject(input) => self.write_input(input, as_object(name, value)?),
            _ => Err(wrong_value(graphql_type, value)),
        }
    }
}

/// Which keys an object has: the names of its fields, or the aliases of selections.
struct Keys<'a> {
    context: &'a Context,
    object: &'a GraphQLObjectType,
    selected: Option<Selected>,
}
struct Selected {
    selections: Arc<dyn EngineSelectionSet>,
    /// The field for each key.
    fields: IndexMap<String, SelectedField>,
}
struct SelectedField {
    name: String,
    /// Whether something is selected below it.
    has_selections: bool,
}
/// The field that a key stands for.
struct Field {
    name: String,
    field_type: Type,
    /// `None` if they are not valid.
    arguments: Option<Arc<JsonMap>>,
    /// Whether the value is for any arguments: the field has none, or nobody said which ones they are.
    fits_all_arguments: bool,
    /// What is selected below it.
    below: Option<Arc<dyn EngineSelectionSet>>,
}
impl<'a> Keys<'a> {
    fn new(
        context: &'a Context,
        object: &'a GraphQLObjectType,
        selections: Option<&dyn EngineSelectionSet>,
    ) -> Result<Self, Error> {
        let Some(selections) = selections else { return Ok(Self { context, object, selected: None }) };
        let selections = selections.selection_set_for_type(&object.name)?;
        let mut on_object = selections.selections();
        // There can be selections of other types that the object could have had.
        on_object.retain(|selection| {
            selection.field_name == TYPENAME || object.fields.contains_key(selection.field_name.as_str())
        });
        check_typename_is_no_alias(&on_object)?;

        let mut fields = IndexMap::default();
        for selection in on_object {
            fields
                .entry(selection.selection_name)
                .or_insert(SelectedField { name: selection.field_name, has_selections: false });
        }
        for selection in selections.traversable_selections() {
            fields.entry(selection.selection_name).and_modify(|field| field.has_selections = true);
        }
        Ok(Self { context, object, selected: Some(Selected { selections, fields }) })
    }
    /// The field that the key stands for. `None` if there is no such field or selection.
    fn field(&self, key: &str) -> Result<Option<Field>, Error> {
        match &self.selected {
            Some(selected) => self.selected_field(selected, key),
            None => Ok(self.field_with_default_arguments(key)),
        }
    }

    /// The field with this name, for a key that is not an alias.
    fn field_with_default_arguments(&self, name: &str) -> Option<Field> {
        let field_type = self.type_of_field(name)?;
        let definitions = self.object.fields.get(name).map_or(&[][..], |field| &field.arguments);
        // Without them, the field cannot be selected without arguments, so nobody said which ones the value is for.
        let defaults = argument_values(self.context.schema().schema(), definitions, &[], &JsonMap::new()).ok();
        let fits_all_arguments = definitions.is_empty() || defaults.is_none();
        let arguments = Some(defaults.unwrap_or_default().into());
        Some(Field { name: name.to_owned(), field_type, arguments, fits_all_arguments, below: None })
    }

    /// The field that is selected with this alias, with its arguments and what is selected below it.
    fn selected_field(&self, selected: &Selected, alias: &str) -> Result<Option<Field>, Error> {
        let Some(SelectedField { name, has_selections }) = selected.fields.get(alias) else { return Ok(None) };
        let Some(field_type) = self.type_of_field(name) else { return Ok(None) };
        let type_name = &self.object.name;
        let selections = &selected.selections;
        let arguments = match name.as_str() {
            TYPENAME => Some(Arc::default()),
            _ => selections.arguments_of_selection(type_name, alias).ok().map(Option::unwrap_or_default),
        };
        // Everything that is selected below the alias counts, also if a part of it is on an interface of the object.
        let below = match has_selections {
            true => Some(selections.selection_set_for_selection(type_name, alias)?),
            false => None,
        };
        let fits_all_arguments = self.object.fields.get(name.as_str()).is_none_or(|field| field.arguments.is_empty());
        Ok(Some(Field { name: name.clone(), field_type, arguments, fits_all_arguments, below }))
    }

    /// The type of a field of the object, also of `__typename`, which is not among its fields.
    fn type_of_field(&self, name: &str) -> Option<Type> {
        if name == TYPENAME {
            return Some(Type::Named(Name::new_static_unchecked("String")).non_null());
        }
        self.object.fields.get(name).map(|field| field.ty.clone())
    }
}
