//! Answers a list of nodes in one step: loads all nodes with one call, and makes the JSON of the list from their data.
//!
//! [`Selected`] says what is selected on the nodes. It exists only if nothing there needs a result of its own: no
//! access checks, no resolvers of fields, no `@parent`, no interfaces. This is found out once for each place of the
//! query. [`ListOfNodes`] then has the nodes of one list.
//!
//! There is no error handling here, like in `plain_fields`: `None` means that something is not as it should be. Then
//! the list takes the usual way, one object at a time, which reports the error. It does not load anything again, since
//! it finds what was loaded here in [`LoadedTogether`].
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::ExtendedType;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use serde_json::Value as JsonValue;

use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_helpers::{collect_context, engine_selection_set};
use crate::runtime::execution::loaded_together::{Announced, LoadedTogether};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::plain_fields::{needs_results, Shape};
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData, NodeReference};

/// How many levels of objects in memory can be below a node.
const MAX_LEVELS: usize = 8;

/// What is selected on nodes of one type.
pub struct Selected(Vec<SelectedField>);
/// A field that is read from the data of the node.
struct SelectedField {
    field: Arc<CollectedField>,
    shape: Shape,
}

type Data = Arc<dyn EngineObjectData>;

impl Selected {
    /// What is selected on the current field, or `None` if its value has to take the usual way.
    pub fn new<'a>(parameters: &ExecutionParameters, field: &'a CollectedField) -> Option<&'a Self> {
        let is_usual = needs_results(parameters)
            || !parameters.request.instrumentation.is_none()
            // Completed a second time if it is non-null, see `makes_object_null`.
            || parameters.constants.operation.operation_type == OperationType::Mutation;
        if is_usual {
            return None;
        }
        field.selected_together(|| Self::of(parameters, field))
    }

    fn of(parameters: &ExecutionParameters, field: &CollectedField) -> Option<Self> {
        let registry = &parameters.request.dispatcher_registry;
        let schema = parameters.schema().schema();
        let type_name = parameters.step_info.ty.inner_named_type();
        let ExtendedType::Object(object_type) = schema.types.get(type_name)? else { return None };
        let resolver = registry.node_resolver(&object_type.name)?;
        if registry.type_checker(&object_type.name).is_some() || resolver.is_selective() || !resolver.is_batching() {
            return None;
        }
        let context = collect_context(parameters);
        let selections = field.selection_set().ok()??;
        let collected = parameters.constants.collect_fields.collect(&context, selections, &object_type.name, None);
        let collected = collected.ok().filter(|collected| collected.enabled_defer.is_none())?;
        let fields = collected.fields.values().map(|field| SelectedField::of(parameters, object_type, field));
        fields.collect::<Option<_>>().map(Self)
    }

    /// The JSON of a node with its data.
    fn to_json(&self, schema: &GraphQLSchema, node: &NodeReference, data: &Data) -> Option<JsonValue> {
        let data = data.as_sync()?;
        let mut object = JsonMap::with_capacity(self.0.len());
        for SelectedField { field, shape } in &self.0 {
            let (name, key) = (field.field_name(), field.response_key());
            let value = match name.as_str() {
                // Only the reference knows the `id` of a node for sure.
                "id" => node.id().into(),
                _ => shape.read(schema, data, [name, key])?,
            };
            object.insert(key.to_string(), value);
        }
        Some(JsonValue::Object(object))
    }
}

impl SelectedField {
    fn of(
        parameters: &ExecutionParameters,
        object_type: &GraphQLObjectType,
        field: &Arc<CollectedField>,
    ) -> Option<Self> {
        let name = field.field_name();
        if name == "__typename" {
            return Some(Self { field: field.clone(), shape: Shape::TypeName(object_type.name.clone()) });
        }
        let registry = &parameters.request.dispatcher_registry;
        let definition = object_type.fields.get(name)?;
        let is_usual = registry.field_checker(&object_type.name, name).is_some()
            || registry.field_resolver(&object_type.name, name).is_some()
            || is_parent_field(definition)
            || !definition.arguments.is_empty()
            || !field.child_plans().is_empty();
        if is_usual {
            return None;
        }
        let shape = Shape::of_value(parameters, &definition.ty, field, MAX_LEVELS).ok()??;
        Some(Self { field: field.clone(), shape })
    }
}

/// A list of nodes that one call of their resolver loads.
pub struct ListOfNodes<'a> {
    selected: &'a Selected,
    /// Those of the field with the list.
    parameters: &'a ExecutionParameters,
    list: EngineValue,
    /// All nodes in the list, in their order.
    nodes: Vec<Arc<NodeReference>>,
    /// For the node resolver, the same for all nodes.
    context: EngineExecutionContextImpl,
    selections: Arc<dyn EngineSelectionSet>,
    announced: Announced,
}
impl<'a> ListOfNodes<'a> {
    /// Tells everybody in `loaded` what is going to be loaded, but does not start yet. `None` means that the list has
    /// to take the usual way.
    pub fn new(
        selected: &'a Selected,
        parameters: &'a Arc<ExecutionParameters>,
        list: EngineValue,
        loaded: &LoadedTogether,
    ) -> Option<Self> {
        let mut nodes = Vec::new();
        add_nodes(parameters, &list, &mut nodes)?;
        // The place of the first item stands for all.
        let mut place = parameters.clone();
        while place.step_info.ty.is_list() {
            place = place.for_list_item(0).ok()?;
        }
        let context = place.engine_execution_context();
        let selections = engine_selection_set(&place, &context, false).ok()??;
        let announced = loaded.announce(nodes.iter().map(|node| node.clone() as Data).collect());
        Some(Self { selected, parameters, list, nodes, context, selections, announced })
    }

    /// Loads the nodes, and gives the JSON of the list.
    pub async fn answer(self) -> Option<JsonValue> {
        let loaded = NodeReference::resolve_all(&self.nodes, &self.selections, &self.context).await;
        let schema = self.parameters.request.scoped_schema.schema();
        let to_json = |(node, data): (&Arc<NodeReference>, &Result<Data, _>)| {
            self.selected.to_json(schema, node, data.as_ref().ok()?)
        };
        let objects = self.nodes.iter().zip(&loaded).map(to_json).collect::<Option<Vec<_>>>();
        self.announced.finish(loaded);
        with_objects(&self.parameters.step_info.ty, &self.list, &mut objects?.into_iter())
    }
}

/// Adds the nodes in a value, in their order. `None` if there is something else in it.
fn add_nodes(parameters: &ExecutionParameters, value: &EngineValue, nodes: &mut Vec<Arc<NodeReference>>) -> Option<()> {
    match value {
        EngineValue::Null => Some(()),
        EngineValue::List(items) => items.iter().try_for_each(|item| add_nodes(parameters, item, nodes)),
        value => match LazyEngineObjectData::of(&as_object_data(value)?)?.in_request(&parameters.request) {
            LazyEngineObjectData::Node(node) => {
                nodes.push(node);
                Some(())
            }
            LazyEngineObjectData::RootField(_) => None,
        },
    }
}

/// The JSON of a value, with the next of `json` in the place of each object.
fn with_objects(ty: &Type, value: &EngineValue, json: &mut std::vec::IntoIter<JsonValue>) -> Option<JsonValue> {
    match (value, ty) {
        (EngineValue::Null, ty) => (!ty.is_non_null()).then_some(JsonValue::Null),
        (EngineValue::List(items), Type::List(item) | Type::NonNullList(item)) => {
            items.iter().map(|value| with_objects(item, value, json)).collect()
        }
        (EngineValue::List(_), _) | (_, Type::List(_) | Type::NonNullList(_)) => None,
        _ => json.next(),
    }
}
