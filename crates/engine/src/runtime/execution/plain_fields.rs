//! Writes fields whose values are in memory straight into the response.
//!
//! Most fields of a query are only read from an object that a resolver returned: nothing runs for them, nothing
//! checks them and nobody waits for them. For such a plain field, `field_resolver` starts nothing, and
//! `field_completer` reads the value with [`PlainObject::read`] when it makes the response. All other fields get a
//! result in the `ObjectEngineResult`, an `ExecutionParameters` of their own and so on.
//!
//! Whether a field is plain follows from the query and the registered resolvers and checkers, so it is found out
//! once per request ([`Shape`]). A plain field covers the objects and lists below it, if everything selected in them
//! is plain too.
//!
//! A field with a resolver is not plain, but the list that the resolver returned can be ([`PlainValue`]). Then its
//! items get no results of their own, unless somebody asks for them (`field_resolver::PlainList`).
//!
//! The result must be the same as without this. So there is no error handling here: if a value is not what the
//! schema promises, `read` gives `None`, and the caller takes the usual way, which reports the error.
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Name;
use cortenql_errors::error::Error;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::scalars::scalar_type;
use serde_json::Value as JsonValue;

use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::{CollectContext, Collected, CollectedField};
use crate::runtime::execution::field_helpers::collect_context;
use crate::runtime::execution::parameters::{ExecutionOrigin, ExecutionParameters};
use crate::runtime::object_data::lazy::{as_node, as_object_data, LazyEngineObjectData, NodeReference};
use crate::runtime::object_data::sync::SyncProxyEngineObjectData;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::resolver_data_fetcher::OBJECT_VALUE_MESSAGE;

/// How many levels of objects one plain field can cover. What is below that is plain on its own. This limits the
/// recursion, since a client decides how deep a query is.
const MAX_LEVELS: usize = 8;

/// What a plain field looks like in the response.
pub enum Shape {
    /// The name of the object type.
    TypeName(Name),
    /// A scalar or an enum, or lists of them.
    Leaf(Type),
    /// An object of this one type, or lists of them.
    Object(Type, Vec<PlainField>),
}
/// A selected field of an object that is covered by a plain field.
pub struct PlainField {
    /// The key in the response.
    key: Name,
    /// The name in the schema.
    name: Name,
    /// What to write for it.
    shape: Shape,
}

impl Shape {
    /// The shape of a field of an object of this type, or `None` if the field is not plain.
    fn of(
        parameters: &ExecutionParameters,
        object_type: &GraphQLObjectType,
        field: &CollectedField,
        levels: usize,
    ) -> Result<Option<Self>, Error> {
        let name = field.field_name();
        if name == "__typename" {
            return Ok(Some(Self::TypeName(object_type.name.clone())));
        }
        let registry = &parameters.request.dispatcher_registry;
        let Some(definition) = object_type.fields.get(name) else { return Ok(None) };
        let does_something = !field.field().child_plans.is_empty()
            || registry.field_resolvers.get(&object_type.name, name).is_some()
            || registry.field_checkers.get(&object_type.name, name).is_some()
            // Their values can be wrong, which fails the field.
            || !definition.arguments.is_empty()
            || is_parent_field(definition);
        if does_something {
            return Ok(None);
        }
        Self::of_value(parameters, &definition.ty, field, levels)
    }

    /// The shape of the value of a field, however the field gets it. `None` if something below it is not plain.
    pub(crate) fn of_value(
        parameters: &ExecutionParameters,
        ty: &Type,
        field: &CollectedField,
        levels: usize,
    ) -> Result<Option<Self>, Error> {
        let registry = &parameters.request.dispatcher_registry;
        let schema = parameters.request.active_schema.schema();
        let nested = match schema.types.get(ty.inner_named_type()) {
            Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_)) => return Ok(Some(Self::Leaf(ty.clone()))),
            Some(ExtendedType::Object(nested)) => nested,
            // The type of the object is only known with the value.
            _ => return Ok(None),
        };
        // The value can be a reference to a node, or needs a check of its own.
        if levels == 0
            || registry.node_resolvers.contains_key(nested.name.as_str())
            || registry.type_checkers.contains_key(nested.name.as_str())
        {
            return Ok(None);
        }
        let Some(selections) = field.selection_set()? else { return Ok(None) };
        let context = collect_context(parameters);
        let collected = parameters.constants.collect_fields.collect(&context, selections, &nested.name, None)?;
        if collected.enabled_defer.is_some() {
            return Ok(None);
        }
        let mut fields = Vec::with_capacity(collected.fields.len());
        for (key, field) in &collected.fields {
            let Some(shape) = Self::of(parameters, nested, field, levels - 1)? else { return Ok(None) };
            fields.push(PlainField { key: key.clone(), name: field.field_name().clone(), shape });
        }
        Ok(Some(Self::Object(ty.clone(), fields)))
    }

    /// The JSON for a field of `data` that has this shape. Reads the value as `read_from_parent` does.
    pub(crate) fn read(
        &self,
        schema: &GraphQLSchema,
        data: &dyn SyncEngineObjectData,
        [name, key]: [&str; 2],
    ) -> Option<JsonValue> {
        let ty = match self {
            Self::TypeName(name) => return Some(name.as_str().into()),
            Self::Leaf(ty) | Self::Object(ty, _) => ty,
        };
        let value = read_field(data, name, key).ok()??;
        self.write_owned(schema, ty, value)
    }

    /// Like `write`, but does not copy a scalar that is written as it is.
    fn write_owned(&self, schema: &GraphQLSchema, ty: &Type, value: EngineValue) -> Option<JsonValue> {
        match value {
            EngineValue::Scalar(json) if is_written_as_it_is(schema, ty, &json) => Some(json),
            value => self.write(schema, ty, &value),
        }
    }

    /// The JSON for a value of type `ty`, which is the type of the shape or of items in it.
    pub(crate) fn write(&self, schema: &GraphQLSchema, ty: &Type, value: &EngineValue) -> Option<JsonValue> {
        if value.is_null() {
            return (!ty.is_non_null()).then_some(JsonValue::Null);
        }
        let name = match ty {
            Type::List(item) | Type::NonNullList(item) => {
                let EngineValue::List(items) = value else { return None };
                return items.iter().map(|value| self.write(schema, item, value)).collect();
            }
            Type::Named(name) | Type::NonNullNamed(name) => name,
        };
        let Self::Object(_, fields) = self else { return write_leaf(schema, name, value, ty.is_non_null()) };
        let data = resolved_object(value)?;
        let data = data.as_sync()?;
        let mut object = JsonMap::with_capacity(fields.len());
        for field in fields {
            object.insert(field.key.to_string(), field.shape.read(schema, data, [&field.name, &field.key])?);
        }
        Some(JsonValue::Object(object))
    }
}

/// Whether every field needs a result: in a child plan (resolvers read the results of its fields), or if the operation
/// has a `@defer`.
pub(crate) fn needs_results(parameters: &ExecutionParameters) -> bool {
    parameters.is_child_plan || parameters.constants.can_deliver_in_parts || every_field_has_a_result(parameters)
}

/// Whether a test wants the usual way for all fields.
#[cfg(test)]
pub(super) fn every_field_has_a_result(parameters: &ExecutionParameters) -> bool {
    parameters.request.probe.every_field_has_a_result
}
#[cfg(not(test))]
pub(super) fn every_field_has_a_result(_: &ExecutionParameters) -> bool {
    false
}

/// The value of the current field, or an item of it, if everything selected in it is plain.
pub struct PlainValue<'a> {
    /// The parameters of the field or item.
    parameters: &'a ExecutionParameters,
    /// What the value looks like in the response.
    shape: &'a Shape,
}
impl<'a> PlainValue<'a> {
    /// `None` if something below the field is not plain, or if every field needs a result.
    pub fn new(parameters: &'a ExecutionParameters, field: &'a CollectedField) -> Option<Self> {
        if needs_results(parameters) {
            return None;
        }
        let compute = || Shape::of_value(parameters, &parameters.step_info.ty, field, MAX_LEVELS).ok().flatten();
        Some(Self { parameters, shape: field.value_shape(compute)? })
    }
    /// Whether nothing has to be started for this value. It can still turn out to be wrong.
    pub fn is_in_memory(&self, value: &EngineValue) -> bool {
        match self.shape {
            Shape::TypeName(_) | Shape::Leaf(_) => true,
            Shape::Object(_, fields) => are_in_memory(value, fields),
        }
    }
    /// The value as it appears in the response, or `None` if there is something wrong with it.
    pub fn write(&self, value: &EngineValue) -> Option<JsonValue> {
        self.shape.write(self.parameters.request.scoped_schema.schema(), &self.parameters.step_info.ty, value)
    }
}

/// The current object, if its plain fields can be read from memory.
pub struct PlainObject<'a> {
    /// The parameters of the object.
    parameters: &'a ExecutionParameters,
    /// What the fields are read from.
    data: Arc<dyn EngineObjectData>,
    /// Whether a reference stands for the object. It, and not the object, knows the `id`.
    is_reference: bool,
}
impl<'a> PlainObject<'a> {
    /// `None` if the fields must take the usual way: if every field needs a result, if the object can be asked for
    /// more fields later, or if it is not there yet.
    pub fn new(parameters: &'a ExecutionParameters) -> Option<Self> {
        let is_usual = needs_results(parameters)
            || !matches!(parameters.origin, ExecutionOrigin::ObjectTraversal(_))
            || parameters.current_object_engine_result.object_type().name.starts_with("__");
        if is_usual {
            return None;
        }
        let data = as_object_data(&parameters.source)?;
        let is_reference = LazyEngineObjectData::of(&data).is_some();
        // Not what the reference has at the moment: another place of the query can resolve it again, and then a
        // field that was left out as in memory would be missing when the response is made.
        let data = if is_reference { parameters.current_object_engine_result.data()? } else { data };
        data.as_sync()?;
        Some(Self { parameters, data, is_reference })
    }

    /// The shape of a field of this object, or `None` if the field is not plain.
    fn shape<'f>(&self, field: &'f CollectedField) -> Option<&'f Shape> {
        if self.is_reference && field.field_name() == "id" {
            return None;
        }
        let object_type = self.parameters.current_object_engine_result.object_type();
        // Fields that cannot be collected fail on the usual way too, which reports it.
        field.plain_shape(|| Shape::of(self.parameters, object_type, field, MAX_LEVELS).ok().flatten())
    }

    /// Whether the field is plain and nothing has to be started for it. The value can still turn out to be wrong.
    pub fn is_in_memory(&self, field: &CollectedField) -> bool {
        let (Some(shape), Some(data)) = (self.shape(field), self.data.as_sync()) else { return false };
        match shape {
            Shape::TypeName(_) | Shape::Leaf(_) => true,
            Shape::Object(_, fields) => {
                is_field_in_memory(data, [field.field_name(), &field.field().result_key], fields)
            }
        }
    }

    /// Whether the field is plain, so that `field_resolver` may not have started it.
    pub fn has(&self, field: &CollectedField) -> bool {
        self.shape(field).is_some()
    }

    /// The field as it appears in the response. `None` if it is not plain, or if there is something wrong with it.
    pub fn read(&self, field: &CollectedField) -> Option<JsonValue> {
        self.shape(field)?.read(
            self.parameters.request.scoped_schema.schema(),
            self.data.as_sync()?,
            [field.field_name(), &field.field().result_key],
        )
    }
}

/// What a resolver requires of the object of its field, if all of it is there and nothing guards it: only scalars that
/// are read from an object in memory, or the `id` of a node. The parameters are those of the field.
pub(crate) fn required_in_memory(
    parameters: &ExecutionParameters,
    plan: &QueryPlan,
) -> Result<Option<Arc<dyn SyncEngineObjectData>>, Error> {
    let object_type = parameters.current_object_engine_result.object_type();
    let Some(data) = as_object_data(&parameters.source) else { return Ok(None) };
    let is_reference = LazyEngineObjectData::of(&data).is_some();
    let data = data.as_sync().filter(|_| !is_reference);
    let object = required_of(parameters, object_type, plan, as_node(&parameters.source), data)?;
    Ok(object.map(|object| object as Arc<dyn SyncEngineObjectData>))
}

/// What a resolver requires, if that is only scalars without a name of their own that can be read from an object of
/// this type. Otherwise `None`.
pub(crate) fn required_fields(
    parameters: &ExecutionParameters,
    object_type: &GraphQLObjectType,
    plan: &QueryPlan,
) -> Result<Option<Arc<Collected>>, Error> {
    let is_simple = plan.child_plan_ids.is_empty() && plan.variables_resolvers.is_empty() && plan.has_fixed_fields();
    if !is_simple || every_field_has_a_result(parameters) {
        return Ok(None);
    }
    let collected = plan.root_fields.get_or_collect(&object_type.name, || {
        let context = CollectContext {
            schema: parameters.request.active_schema.clone(),
            variables: Arc::default(),
            fragments: plan.fragments.clone(),
            incremental_execution_enabled: false,
        };
        parameters.constants.collect_fields.collect(&context, &plan.selection_set, &object_type.name, None)
    })?;
    let is_scalar = |field: &Arc<CollectedField>| {
        let shape = field.plain_shape(|| Shape::of(parameters, object_type, field, MAX_LEVELS).ok().flatten());
        matches!(shape, Some(Shape::Leaf(Type::Named(_) | Type::NonNullNamed(_))))
            && field.field_name() == &field.field().result_key
    };
    Ok(collected.fields.values().all(is_scalar).then_some(collected))
}

/// Like `required_in_memory` for any object: a node with its data, if that is loaded, or an object in memory.
pub(crate) fn required_of(
    parameters: &ExecutionParameters,
    object_type: &GraphQLObjectType,
    plan: &QueryPlan,
    node: Option<&NodeReference>,
    data: Option<&dyn SyncEngineObjectData>,
) -> Result<Option<Arc<SyncProxyEngineObjectData>>, Error> {
    let Some(required) = required_fields(parameters, object_type, plan)? else { return Ok(None) };
    let mut values = IndexMap::default();
    for field in required.fields.values() {
        let name = field.field_name();
        let value = match (node, data) {
            (Some(node), _) if name == "id" => EngineValue::Scalar(node.id.as_str().into()),
            (_, Some(data)) => match read_field(data, name, name) {
                Ok(Some(value @ EngineValue::Scalar(_))) if !value.is_null() => value,
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        values.insert(name.to_string(), Ok(value));
    }
    let message = Some(OBJECT_VALUE_MESSAGE.to_owned());
    let object = SyncProxyEngineObjectData::new(object_type.clone(), values, message, IndexSet::default());
    Ok(Some(Arc::new(object)))
}

/// The JSON for a value of a scalar or enum type. `schema` is that of the client, which can hide values of an enum.
fn write_leaf(schema: &GraphQLSchema, type_name: &Name, value: &EngineValue, is_non_null: bool) -> Option<JsonValue> {
    let json = match value {
        EngineValue::Scalar(json) => json,
        value => &value.to_json()?,
    };
    let json = match schema.types.get(type_name)? {
        ExtendedType::Enum(definition) => definition.values.contains_key(json.as_str()?).then(|| json.clone())?,
        _ => scalar_type(type_name).serialize(json).ok()?,
    };
    (!is_non_null || !json.is_null()).then_some(json)
}

/// Whether the value has a scalar type, and `serialize` of that would give the same value.
fn is_written_as_it_is(schema: &GraphQLSchema, ty: &Type, value: &JsonValue) -> bool {
    let (Type::Named(name) | Type::NonNullNamed(name)) = ty else { return false };
    matches!(schema.types.get(name), Some(ExtendedType::Scalar(_))) && scalar_type(name).keeps(value)
}

/// The object that a value is. `None` if it is a reference that has to be resolved first.
fn resolved_object(value: &EngineValue) -> Option<&Arc<dyn EngineObjectData>> {
    let EngineValue::Object(data) = value else { return None };
    LazyEngineObjectData::of(data).is_none().then_some(data)
}

/// The value of a plain field, which has no arguments. `None` if the object does not have it.
pub(crate) fn read_field(data: &dyn SyncEngineObjectData, name: &str, key: &str) -> Result<Option<EngineValue>, Error> {
    data.get_field(name, &JsonMap::new(), key)
}

/// Like [`are_in_memory`], for the value of a field.
fn is_field_in_memory(data: &dyn SyncEngineObjectData, [name, key]: [&str; 2], fields: &[PlainField]) -> bool {
    read_field(data, name, key).is_ok_and(|value| are_in_memory(&value.unwrap_or_default(), fields))
}

/// Whether the objects in a value, and those selected below them, can all be read at once. Nulls can be.
fn are_in_memory(value: &EngineValue, fields: &[PlainField]) -> bool {
    match value {
        EngineValue::Null => true,
        EngineValue::List(items) => items.iter().all(|item| are_in_memory(item, fields)),
        value => resolved_object(value).and_then(|data| data.as_sync()).is_some_and(|data| {
            fields.iter().all(|field| match &field.shape {
                Shape::TypeName(_) | Shape::Leaf(_) => true,
                Shape::Object(_, below) => is_field_in_memory(data, [&field.name, &field.key], below),
            })
        }),
    }
}
