//! Answers a list of objects in one step: each field once for all objects of the list, and not once for each object.
//!
//! [`Selected`] says what is selected on the objects. It exists only if nothing there needs a result of its own: no
//! access checks, no resolvers that take one object at a time, no `@parent`, no interfaces, and no objects below that
//! still have to be loaded. This is found out once for each place of the query. [`ListOfObjects`] then has the objects
//! of one list. It loads them at once if they are nodes, and calls each resolver with all of them.
//!
//! There is no error handling here, like in `plain_fields`: `None` means that something is not as it should be. Then
//! the list takes the usual way, one object at a time, which reports the error. It does not load anything again, since
//! it finds what was loaded here in [`LoadedTogether`].
use std::collections::HashMap;
use std::sync::Arc;

use apollo_compiler::ast::{OperationType, Type};
use apollo_compiler::schema::ExtendedType;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use futures_util::future::{join, join_all};
use serde_json::Value as JsonValue;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_helpers::{collect_context, engine_selection_set, find_required_plan};
use crate::runtime::execution::loaded_together::{Announced, LoadedTogether, What};
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::plain_fields::{needs_results, required_fields, required_of, Shape};
use crate::runtime::object_data::lazy::{as_node_reference, as_object_data, LazyEngineObjectData, NodeReference};
use crate::runtime::object_data::sync::SyncProxyEngineObjectData;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::loaders::FieldResolverDispatcher;
use crate::runtime::resolvers::resolver_data_fetcher::OBJECT_VALUE_MESSAGE;

/// How many levels of objects in memory can be below an object of the list.
const MAX_LEVELS: usize = 8;

/// What is selected on objects of one type.
pub struct Selected {
    object_type: GraphQLObjectType,
    /// Whether the objects are references that a node resolver has to load.
    is_node: bool,
    fields: Vec<SelectedField>,
}
struct SelectedField {
    field: Arc<CollectedField>,
    ty: Type,
    /// `None` if the field is read from the object.
    resolver: Option<Resolver>,
    shape: Shape,
}
struct Resolver {
    dispatcher: Arc<FieldResolverDispatcher>,
    /// What it requires of the object.
    plan: Option<Arc<QueryPlan>>,
    /// Whether it can start before a node is loaded.
    needs_only_id: bool,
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
        let ExtendedType::Object(object_type) = schema.types.get(parameters.step_info.ty.inner_named_type())? else {
            return None;
        };
        let node_resolver = registry.node_resolver(&object_type.name);
        let is_usual = object_type.name.starts_with("__")
            || registry.type_checker(&object_type.name).is_some()
            || node_resolver.is_some_and(|resolver| resolver.is_selective() || !resolver.is_batching());
        if is_usual {
            return None;
        }
        let context = collect_context(parameters);
        let selections = field.selection_set().ok()??;
        let collected = parameters.constants.collect_fields.collect(&context, selections, &object_type.name, None);
        let collected = collected.ok().filter(|collected| collected.enabled_defer.is_none())?;
        let fields = collected.fields.values().map(|field| SelectedField::of(parameters, object_type, field));
        let fields = fields.collect::<Option<_>>()?;
        Some(Self { object_type: object_type.clone(), is_node: node_resolver.is_some(), fields })
    }

    /// The JSON of each object, field by field, so that the fields are in the order of the query. `answers` has the
    /// values of the fields that are not just read from the objects, by the place of the field.
    fn to_json(
        &self,
        schema: &GraphQLSchema,
        objects: &[Data],
        data: &[Data],
        mut answers: HashMap<usize, Vec<JsonValue>>,
    ) -> Option<Vec<JsonValue>> {
        let mut all: Vec<_> = data.iter().map(|_| JsonMap::with_capacity(self.fields.len())).collect();
        for (index, selected) in self.fields.iter().enumerate() {
            let values = match answers.remove(&index) {
                Some(values) => values,
                None => {
                    let (name, key) = (selected.field.field_name(), selected.field.response_key());
                    // Only the reference knows the `id` of a node for sure.
                    let id = |object: &Data| Some(as_node_reference(object).filter(|_| name == "id")?.id().into());
                    let read = |(object, data): (&Data, &Data)| {
                        id(object).or_else(|| selected.shape.read(schema, data.as_sync()?, [name, key]))
                    };
                    objects.iter().zip(data).map(read).collect::<Option<_>>()?
                }
            };
            for (object, value) in all.iter_mut().zip(values) {
                object.insert(selected.field.response_key().to_string(), value);
            }
        }
        Some(all.into_iter().map(JsonValue::Object).collect())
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
            let shape = Shape::TypeName(object_type.name.clone());
            let ty = Type::NonNullNamed(apollo_compiler::name!("String"));
            return Some(Self { field: field.clone(), ty, resolver: None, shape });
        }
        let registry = &parameters.request.dispatcher_registry;
        let definition = object_type.fields.get(name)?;
        if registry.field_checker(&object_type.name, name).is_some() || is_parent_field(definition) {
            return None;
        }
        let resolver = match registry.field_resolver(&object_type.name, name) {
            Some(dispatcher) => Some(Resolver::of(parameters, object_type, dispatcher, field)?),
            None if definition.arguments.is_empty() && field.child_plans().is_empty() => None,
            None => return None,
        };
        let shape = Shape::of_value(parameters, &definition.ty, field, MAX_LEVELS).ok()??;
        Some(Self { field: field.clone(), ty: definition.ty.clone(), resolver, shape })
    }
}

impl Resolver {
    fn of(
        parameters: &ExecutionParameters,
        object_type: &GraphQLObjectType,
        dispatcher: &Arc<FieldResolverDispatcher>,
        field: &CollectedField,
    ) -> Option<Self> {
        let is_usual =
            !dispatcher.is_batching() || dispatcher.is_selective() || dispatcher.query_selection_set().is_some();
        let required = dispatcher.object_selection_set().map(|set| set.id());
        let others = field.child_plans().iter().any(|child| Some(child.required_selection_set_id) != required);
        if is_usual || others {
            return None;
        }
        let plan = required.map(|id| find_required_plan(id, parameters)).transpose().ok()?;
        let needs_only_id = match &plan {
            None => true,
            Some(plan) => {
                let required = required_fields(parameters, object_type, plan).ok()??;
                required.fields.values().all(|field| field.field_name() == "id")
            }
        };
        Some(Self { dispatcher: dispatcher.clone(), plan, needs_only_id })
    }
}

/// A list whose objects are answered together.
pub struct ListOfObjects<'a> {
    selected: &'a Selected,
    /// Those of the field with the list.
    parameters: &'a ExecutionParameters,
    list: EngineValue,
    /// All objects in the list, in their order. For nodes, the references.
    objects: Arc<[Data]>,
    /// The load of the nodes, if they are some.
    nodes: Option<NodeLoad>,
    calls: Vec<Call<'a>>,
    loaded: &'a LoadedTogether,
}

impl<'a> ListOfObjects<'a> {
    /// Tells everybody in `loaded` what is going to be loaded, but does not start yet. `None` means that the list has
    /// to take the usual way.
    pub fn new(
        selected: &'a Selected,
        parameters: &'a Arc<ExecutionParameters>,
        field: &CollectedField,
        list: EngineValue,
        loaded: &'a LoadedTogether,
    ) -> Option<Self> {
        let mut objects = Vec::new();
        add_objects(&list, &mut objects)?;
        // The place of the first item stands for all.
        let mut place = parameters.clone();
        while place.step_info.ty.is_list() {
            place = place.for_list_item(0).ok()?;
        }
        let mut nodes = None;
        if selected.is_node {
            let request = &place.request;
            let references = objects.iter().map(|data| match LazyEngineObjectData::of(data)?.in_request(request) {
                LazyEngineObjectData::Node(node) => Some(node),
                LazyEngineObjectData::RootField(_) => None,
            });
            let references = references.collect::<Option<Vec<_>>>()?;
            objects = references.iter().map(|node| node.clone() as Data).collect();
            nodes = Some(references);
        } else if !objects.iter().all(is_in_memory) {
            return None;
        }
        let objects: Arc<[Data]> = objects.into();

        let mut calls = Vec::new();
        // Without objects there is nothing to call the resolvers for.
        if let Some(first) = objects.first() {
            let results = ObjectEngineResult::new(selected.object_type.clone());
            let of_objects = place.for_object_traversal(field, &results, &EngineValue::Object(first.clone())).ok()?;
            for (index, field) in selected.fields.iter().enumerate() {
                if let Some(resolver) = &field.resolver {
                    calls.push(Call::new(index, field, resolver, &of_objects, &objects, loaded)?);
                }
            }
        }
        let nodes = match nodes {
            Some(references) => Some(NodeLoad::new(place, references, loaded.announce(What::Data, &objects))?),
            None => None,
        };
        Some(Self { selected, parameters, list, objects, nodes, calls, loaded })
    }

    /// Loads everything, and gives the JSON of the list.
    pub async fn answer(self) -> Option<JsonValue> {
        let Self { selected, parameters, list, objects, nodes, calls, loaded } = self;
        // A resolver that only needs the `id` does not wait for the nodes.
        let (early, late): (Vec<_>, Vec<_>) = calls.into_iter().partition(|call| call.resolver.needs_only_id);
        let early = join_all(early.into_iter().map(|call| loaded.watch(call.answer(&objects, None))));
        let rest = async {
            let data = match nodes {
                Some(nodes) => nodes.load().await?,
                None => objects.clone(),
            };
            let late = late.into_iter().map(|call| loaded.watch(call.answer(&objects, Some(&data))));
            Some((join_all(late).await, data))
        };
        let (rest, mut answers) = join(loaded.watch(rest), early).await;
        let (late, data) = rest?;
        answers.extend(late);
        let schema = parameters.request.scoped_schema.schema();
        let json = selected.to_json(schema, &objects, &data, answers.into_iter().collect::<Option<_>>()?)?;
        with_objects(&parameters.step_info.ty, &list, &mut json.into_iter())
    }
}

/// One call of the node resolver, for all nodes.
struct NodeLoad {
    context: EngineExecutionContextImpl,
    selections: Arc<dyn EngineSelectionSet>,
    nodes: Vec<Arc<NodeReference>>,
    announced: Announced,
}
impl NodeLoad {
    fn new(place: Arc<ExecutionParameters>, nodes: Vec<Arc<NodeReference>>, announced: Announced) -> Option<Self> {
        let context = place.engine_execution_context();
        let selections = engine_selection_set(&place, &context, false).ok()??;
        Some(Self { context, selections, nodes, announced })
    }
    /// The data of all nodes, or `None` if one of them failed.
    async fn load(self) -> Option<Arc<[Data]>> {
        let loaded = NodeReference::resolve_all(&self.nodes, &self.selections, &self.context).await;
        let data = loaded.iter().map(|data| data.clone().ok()).collect();
        self.announced.finish(loaded.into_iter().map(|data| data.map(EngineValue::Object)).collect());
        data
    }
}

/// One call of the resolver of a field, for all objects.
struct Call<'a> {
    /// The place of the field in the selection.
    index: usize,
    selected: &'a SelectedField,
    resolver: &'a Resolver,
    /// Those of the field.
    parameters: Arc<ExecutionParameters>,
    arguments: Arc<JsonMap>,
    announced: Announced,
}
impl<'a> Call<'a> {
    /// `None` if the arguments are wrong.
    fn new(
        index: usize,
        selected: &'a SelectedField,
        resolver: &'a Resolver,
        of_objects: &Arc<ExecutionParameters>,
        objects: &Arc<[Data]>,
        loaded: &LoadedTogether,
    ) -> Option<Self> {
        let object_type = of_objects.current_object_engine_result.object_type();
        let parameters = of_objects.for_field(object_type, &selected.field).ok()?;
        let arguments = parameters.step_info.arguments().ok()?;
        let what = What::Field(selected.field.field_name().clone(), arguments.clone());
        let announced = loaded.announce(what, objects);
        Some(Self { index, selected, resolver, parameters, arguments, announced })
    }

    /// The JSON of the field for each object, with the place of the field. `data` is what the objects have, unless
    /// they are nodes that are not loaded yet.
    async fn answer(self, objects: &[Data], data: Option<&[Data]>) -> Option<(usize, Vec<JsonValue>)> {
        let required = self.required(objects, data)?;
        let mut context = self.parameters.engine_execution_context();
        context.current_resolver = self.parameters.field_resolver_caller();
        let selections = engine_selection_set(&self.parameters, &context, false).ok()?;
        let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
        let values = self.resolver.dispatcher.resolve_all(&self.arguments, required, selections, &context).await;
        let values = self.announced.finish(values);
        let schema = self.parameters.request.scoped_schema.schema();
        let SelectedField { ty, shape, .. } = self.selected;
        let answers =
            values.iter().map(|value| shape.write(schema, ty, value.as_ref().ok()?)).collect::<Option<_>>()?;
        Some((self.index, answers))
    }

    /// What the resolver requires of each object.
    fn required(&self, objects: &[Data], data: Option<&[Data]>) -> Option<Vec<Arc<dyn SyncEngineObjectData>>> {
        let object_type = self.parameters.current_object_engine_result.object_type();
        let Some(plan) = &self.resolver.plan else {
            let nothing: Arc<dyn SyncEngineObjectData> =
                Arc::new(SyncProxyEngineObjectData::empty(object_type.clone(), OBJECT_VALUE_MESSAGE));
            return Some(vec![nothing; objects.len()]);
        };
        let of_object = |(index, object): (usize, &Data)| {
            let data = data.unwrap_or(objects)[index].as_sync();
            let required = required_of(&self.parameters, object_type, plan, as_node_reference(object), data).ok()??;
            Some(required as Arc<dyn SyncEngineObjectData>)
        };
        objects.iter().enumerate().map(of_object).collect()
    }
}

/// Whether the fields of the object can be read at once.
fn is_in_memory(object: &Data) -> bool {
    object.as_sync().is_some() && LazyEngineObjectData::of(object).is_none()
}

/// Adds the objects in a value, in their order. `None` if there is something else in it.
fn add_objects(value: &EngineValue, objects: &mut Vec<Data>) -> Option<()> {
    match value {
        EngineValue::Null => Some(()),
        EngineValue::List(items) => items.iter().try_for_each(|item| add_objects(item, objects)),
        value => {
            objects.push(as_object_data(value)?);
            Some(())
        }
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
