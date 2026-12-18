use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::ast::FieldDefinition;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node};
use viaduct_errors::throwable::{IllegalStateException, Throwable};
use viaduct_graphql::values_resolver::argument_values;

use super::{Fields, KeyTree, KeyTreeFilter};
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::collect_fields::{
    CachedCollectFields, CollectContext, CollectFields, Collected, CollectedField,
};
use crate::runtime::execution::field_helpers::collect_context;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::{QueryPlan, SelectionSet};
use crate::runtime::select::ExecutionSelectionSet;

/// What the selections of a plan are collected with. Cheap to clone.
#[derive(Clone)]
pub struct PlanContext {
    pub collect: CollectContext,
    pub collect_fields: Arc<CachedCollectFields>,
}
impl PlanContext {
    /// For the plan of the parameters.
    pub fn new(parameters: &ExecutionParameters) -> Self {
        Self { collect: collect_context(parameters), collect_fields: parameters.constants.collect_fields.clone() }
    }
    /// The same, for another plan with the same variables.
    pub fn for_plan(&self, plan: &QueryPlan) -> Self {
        let collect = CollectContext { fragments: plan.fragments.clone(), ..self.collect.clone() };
        Self { collect, ..self.clone() }
    }

    pub(crate) fn fields(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<Arc<Collected>> {
        self.collect_fields.collect(&self.collect, selection_set, object_type, None)
    }

    /// The definition of a collected field, and its key with the coerced arguments.
    pub(crate) fn resolve(&self, object_type: &Name, field: &CollectedField) -> Outcome<(&Node<FieldDefinition>, Key)> {
        let schema = self.collect.schema.schema();
        let name = field.field_name();
        let definition = schema.type_field(object_type, name);
        let definition =
            definition.map_err(|_| Throwable::message(format!("Unknown field '{name}' for type {object_type}")))?;
        let arguments = match definition.arguments.is_empty() {
            true => JsonMap::new(),
            false => {
                argument_values(schema, &definition.arguments, &field.field().field.arguments, &self.collect.variables)?
            }
        };
        Ok((&definition.node, Key::new(name.clone(), field.alias().cloned(), arguments)))
    }
}

/// The fields that the parameters select on the current object. Not those of required selections.
pub fn selected_key_tree(parameters: &ExecutionParameters) -> Outcome<KeyTree> {
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let tree = key_tree(&parameters.query_plan, parameters, &parameters.selection_set, Some(object_type))?;
    Ok(tree.without_empty_type_branches())
}

/// The fields that are selected below a field, as far as the filter keeps them.
pub fn key_tree_below(
    parameters: &ExecutionParameters,
    field: &CollectedField,
    filter: &dyn KeyTreeFilter,
) -> Outcome<KeyTree> {
    let Some(selection_set) = field.selection_set()? else { return Ok(KeyTree::empty()) };
    let tree = key_tree(&parameters.query_plan, parameters, selection_set, None)?;
    Ok(tree.filter(filter).without_empty_type_branches())
}

/// The fields of some selections of a plan. Selections on an abstract type can be narrowed to an
/// object type.
pub fn key_tree(
    plan: &Arc<QueryPlan>,
    parameters: &ExecutionParameters,
    selection_set: &Arc<SelectionSet>,
    object_type: Option<&Name>,
) -> Outcome<KeyTree> {
    let builder = match Arc::ptr_eq(plan, &parameters.query_plan) {
        true => parameters.constants.key_tree_builders.builder_for(parameters),
        // Derived plans are used once and would only fill the cache.
        false => Arc::new(KeyTreeBuilder::new(plan, PlanContext::new(parameters).for_plan(plan))),
    };
    builder.build(selection_set, object_type)
}

/// Shares builders within one execution. This way the items of a list, which have the same
/// selections, also share their tree. By the addresses of the plan and its variables. The builder keeps
/// both, so their addresses are not used for others.
#[derive(Default)]
pub struct KeyTreeBuilders(Mutex<HashMap<(usize, usize), Arc<KeyTreeBuilder>>>);

impl KeyTreeBuilders {
    const MAX_BUILDERS: usize = 256;

    fn builder_for(&self, parameters: &ExecutionParameters) -> Arc<KeyTreeBuilder> {
        let key = (address(&parameters.query_plan), address(&parameters.coerced_variables));
        let mut builders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(builder) = builders.get(&key) {
            return builder.clone();
        }
        let builder = Arc::new(KeyTreeBuilder::new(&parameters.query_plan, PlanContext::new(parameters)));
        // Child plans can have new variables for every object, which would add an entry per object.
        if builders.len() < Self::MAX_BUILDERS {
            builders.insert(key, builder.clone());
        }
        builder
    }
}

/// Builds the trees for the selections of one plan. Equal parts are shared.
pub struct KeyTreeBuilder {
    plan: Arc<QueryPlan>,
    context: PlanContext,
    known: Mutex<Known>,
}
#[derive(Default)]
struct Known {
    /// By the address of the selections and the type they are on. The selections are kept, so that
    /// their address is not used for others.
    built: HashMap<(usize, Name), (Arc<SelectionSet>, KeyTree)>,
    /// Collecting fields can merge the same selections again and again. By their addresses.
    merged: HashMap<Vec<usize>, Arc<SelectionSet>>,
}

fn address<T>(value: &Arc<T>) -> usize {
    Arc::as_ptr(value) as usize
}

impl KeyTreeBuilder {
    pub fn new(plan: &Arc<QueryPlan>, context: PlanContext) -> Self {
        Self { plan: plan.clone(), context, known: Mutex::default() }
    }

    pub fn build(&self, selection_set: &Arc<SelectionSet>, object_type: Option<&Name>) -> Outcome<KeyTree> {
        let on_type = object_type.unwrap_or(&selection_set.parent_type);
        let key = (address(selection_set), on_type.clone());
        // Not locked while building, because that comes back here for nested selections.
        if let Some((_, tree)) = self.known.lock().unwrap_or_else(PoisonError::into_inner).built.get(&key) {
            return Ok(tree.clone());
        }
        let mut by_type: IndexMap<Name, Fields> = IndexMap::default();
        for object_type in self.context.collect.schema.rels().possible_object_types(on_type)?.iter() {
            let fields = self.fields_for(selection_set, object_type)?;
            if !fields.is_empty() || self.has_conditionally_excluded(selection_set, object_type)? {
                by_type.insert(object_type.clone(), fields);
            }
        }
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = known.built.entry(key);
        Ok(entry.or_insert_with(|| (selection_set.clone(), KeyTree::new(by_type))).1.clone())
    }

    fn fields_for(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<Fields> {
        let mut fields = Fields::default();
        for field in self.context.fields(selection_set, object_type)?.fields.values() {
            let (_, key) = self.context.resolve(object_type, field)?;
            let below = match self.selections_below(field)? {
                Some(selections) => self.build(&selections, None)?,
                None => KeyTree::empty(),
            };
            let below = fields.get(&key).map_or_else(|| below.clone(), |known| known.plus(&below));
            fields.insert(key, below);
        }
        Ok(fields)
    }

    fn selections_below(&self, field: &CollectedField) -> Outcome<Option<Arc<SelectionSet>>> {
        let occurrences = field.occurrences();
        if occurrences.len() == 1 {
            return Ok(field.selection_set()?.cloned());
        }
        let sets: Vec<_> =
            occurrences.iter().filter_map(|occurrence| occurrence.field.selection_set.as_ref()).map(address).collect();
        if sets.is_empty() {
            return Ok(None);
        }
        if sets.len() != occurrences.len() {
            let message = "Cannot merge fields with different subselection flavors";
            return Err(IllegalStateException(message.into()).into());
        }
        let Some(merged) = field.selection_set()? else { return Ok(None) };
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Some(known.merged.entry(sets).or_insert_with(|| merged.clone()).clone()))
    }

    fn has_conditionally_excluded(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<bool> {
        let selections =
            ExecutionSelectionSet::create(&self.context, object_type, selection_set.clone(), Some(self.plan.clone()))?;
        Ok(selections.has_conditionally_excluded())
    }
}
