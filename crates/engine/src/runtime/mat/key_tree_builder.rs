//! Builds key trees from the selections of a query plan.
//!
//! The selections are collected for each possible object type with the variables of the execution, so a tree
//! has only the fields that would really be executed, each with its coerced arguments.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::ast::FieldDefinition;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_graphql::values_resolver::argument_values;

use super::{Fields, KeyTree, KeyTreeFilter};
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::{
    CachedCollectFields, CollectContext, CollectFields, Collected, CollectedField,
};
use crate::runtime::execution::field_helpers::collect_context;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::{QueryPlan, SelectionSet};
use crate::runtime::select::ExecutionSelectionSet;
use crate::runtime::value::Outcome;

/// What the selections of a plan are collected with. Cheap to clone.
#[derive(Clone)]
pub struct PlanContext {
    /// The schema, variables and fragments to collect with.
    pub collect: CollectContext,
    /// The cache of collected fields of the execution.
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

    /// The fields that the selections give on an object of this type.
    pub(crate) fn fields(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<Arc<Collected>> {
        self.collect_fields.collect(&self.collect, selection_set, object_type, None)
    }

    /// The definition of a collected field, and its key with the coerced arguments. `None` if the arguments are
    /// invalid: such a field is never fetched, and completing it reports what is wrong. Fails if the type has no
    /// such field.
    pub(crate) fn resolve(
        &self,
        object_type: &Name,
        field: &CollectedField,
    ) -> Outcome<Option<(&Node<FieldDefinition>, Key)>> {
        let schema = self.collect.schema.schema();
        let name = field.field_name();
        let definition = schema.type_field(object_type, name);
        let definition =
            definition.map_err(|_| Throwable::message(format!("Unknown field '{name}' for type {object_type}")))?;
        let arguments = match definition.arguments.is_empty() {
            true => Ok(JsonMap::new()),
            false => {
                argument_values(schema, &definition.arguments, &field.field().field.arguments, &self.collect.variables)
            }
        };
        Ok(arguments.ok().map(|values| (&definition.node, Key::new(name.clone(), field.alias().cloned(), values))))
    }
}

/// The fields that the parameters select on the current object. Not those of required selections.
pub fn selected_key_tree(parameters: &ExecutionParameters) -> Outcome<KeyTree> {
    let object_type = &parameters.current_object_engine_result.object_type().name;
    let tree = key_tree(&parameters.plan.query_plan, parameters, &parameters.selection_set, Some(object_type))?;
    Ok(tree.without_empty_type_branches())
}

/// The fields that are selected below a field, as far as the filter keeps them. Empty for a field without
/// selections.
pub fn key_tree_below(
    parameters: &ExecutionParameters,
    field: &CollectedField,
    filter: &dyn KeyTreeFilter,
) -> Outcome<KeyTree> {
    let Some(selection_set) = field.selection_set()? else { return Ok(KeyTree::empty()) };
    let tree = key_tree(&parameters.plan.query_plan, parameters, selection_set, None)?;
    Ok(tree.filter(filter).without_empty_type_branches())
}

/// The fields of some selections of a plan. Selections on an abstract type can be narrowed to an
/// object type.
///
/// The plan of the parameters uses the shared builder of the execution. Another plan gets a builder of its own.
pub fn key_tree(
    plan: &Arc<QueryPlan>,
    parameters: &ExecutionParameters,
    selection_set: &Arc<SelectionSet>,
    object_type: Option<&Name>,
) -> Outcome<KeyTree> {
    let builder = match Arc::ptr_eq(plan, &parameters.plan.query_plan) {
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
    /// No more builders are kept than this. Beyond it, each call gets a new one.
    const MAX_BUILDERS: usize = 256;

    /// The builder for the plan and the variables of the parameters.
    fn builder_for(&self, parameters: &ExecutionParameters) -> Arc<KeyTreeBuilder> {
        let key = (address(&parameters.plan.query_plan), address(&parameters.plan.coerced_variables));
        let mut builders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(builder) = builders.get(&key) {
            return builder.clone();
        }
        let builder = Arc::new(KeyTreeBuilder::new(&parameters.plan.query_plan, PlanContext::new(parameters)));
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
    /// What was built before.
    known: Mutex<Known>,
}
/// The memo of a builder.
#[derive(Default)]
struct Known {
    /// By the address of the selections and the type they are on. The selections are kept, so that
    /// their address is not used for others.
    built: HashMap<(usize, Name), (Arc<SelectionSet>, KeyTree)>,
    /// Collecting fields can merge the same selections again and again. By their addresses.
    merged: HashMap<Vec<usize>, Arc<SelectionSet>>,
}

/// Identifies a shared value in memory.
fn address<T>(value: &Arc<T>) -> usize {
    Arc::as_ptr(value) as usize
}

impl KeyTreeBuilder {
    /// A builder for the selections of `plan`. `context` must be for the same plan.
    pub fn new(plan: &Arc<QueryPlan>, context: PlanContext) -> Self {
        Self { plan: plan.clone(), context, known: Mutex::default() }
    }

    /// The tree of the selections on `object_type`, or on the type that the selections are on.
    ///
    /// The tree has every possible object type that has fields, and also those where a field was left out by a
    /// condition. The result is remembered for the same selections and type.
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

    /// The fields of the selections on one object type, each with the tree below it. Fields with the same key
    /// are merged.
    fn fields_for(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<Fields> {
        let mut fields = Fields::default();
        for field in self.context.fields(selection_set, object_type)?.fields.values() {
            let Some((_, key)) = self.context.resolve(object_type, field)? else { continue };
            let below = match self.selections_below(field)? {
                Some(selections) => self.build(&selections, None)?,
                None => KeyTree::empty(),
            };
            let below = fields.get(&key).map_or_else(|| below.clone(), |known| known.plus(&below));
            fields.insert(key, below);
        }
        Ok(fields)
    }

    /// The selections below a field, merged over all of its occurrences.
    ///
    /// The merged selections are remembered by their parts, so that the same merge gives the same value and
    /// `build` finds its tree again. Fails if only some occurrences have selections.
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

    /// Whether a condition, such as `@skip`, left out a field of the selections on this type.
    fn has_conditionally_excluded(&self, selection_set: &Arc<SelectionSet>, object_type: &Name) -> Outcome<bool> {
        let selections =
            ExecutionSelectionSet::create(&self.context, object_type, selection_set.clone(), Some(self.plan.clone()))?;
        Ok(selections.has_conditionally_excluded())
    }
}
