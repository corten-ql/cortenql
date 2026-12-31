//! What the engine calls for fields, nodes and access checks, and where it finds them.
//!
//! A dispatcher wraps one executor of a module and hides how it is called (directly, or through a data
//! loader). The [`DispatcherRegistry`] of a schema maps coordinates and type names to dispatchers. It is built at
//! startup by `module_loading` and read by execution.
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use crate::api::checker_executor::CheckerExecutor;
use crate::api::coordinate::Coordinate;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::runtime::resolvers::loaders::{FieldResolverDispatcher, NodeResolverDispatcher};

/// The access check of a field or a type. `execution::check` runs it.
pub struct CheckerDispatcher {
    /// The executor of the module.
    pub executor: Arc<dyn CheckerExecutor>,
}
impl CheckerDispatcher {
    /// Wraps `executor`.
    pub fn new(executor: Arc<dyn CheckerExecutor>) -> Self {
        Self { executor }
    }
}

/// The required selection sets of one resolver or checker.
type RequiredSelections = Vec<Arc<RequiredSelectionSet>>;

/// Finds the selections that resolvers and checkers require. Unknown names require nothing.
pub trait RequiredSelectionSetRegistry: Send + Sync {
    /// The object and the query selections of the resolver of the field, in that order.
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    /// All selections that the checker of the field requires.
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    /// All selections that the checker of the type requires.
    fn for_type_checker(&self, type_name: &str) -> RequiredSelections;
    /// Those of the resolver, followed by those of the checker.
    fn for_field(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        let mut all = self.for_field_resolver(type_name, field_name);
        all.extend(self.for_field_checker(type_name, field_name));
        all
    }
}

/// Values by the coordinate (type name, field name) of a field.
///
/// Execution looks up every field of every object here. A map with a [`Coordinate`] as its key would need two new
/// strings for each lookup, so this has a map of the fields for each type.
#[derive(Clone)]
pub struct ByCoordinate<T> {
    by_type: HashMap<String, HashMap<String, T>>,
}
impl<T> Default for ByCoordinate<T> {
    fn default() -> Self {
        Self { by_type: HashMap::new() }
    }
}
impl<T> ByCoordinate<T> {
    /// Sets the value of a field, and replaces the one that it had.
    pub fn insert(&mut self, coordinate: Coordinate, value: T) {
        self.by_type.entry(coordinate.type_name).or_default().insert(coordinate.field_name, value);
    }
    /// The value of the field, if it has one.
    pub fn get(&self, type_name: &str, field_name: &str) -> Option<&T> {
        self.by_type.get(type_name)?.get(field_name)
    }
    /// The number of fields that have a value.
    pub fn len(&self) -> usize {
        self.by_type.values().map(HashMap::len).sum()
    }
    /// Whether no field has a value.
    pub fn is_empty(&self) -> bool {
        self.by_type.is_empty()
    }
}

/// Finds the dispatchers. The default has none.
#[derive(Default)]
pub struct DispatcherRegistry {
    /// Resolvers by the coordinate of their field.
    pub field_resolvers: ByCoordinate<Arc<FieldResolverDispatcher>>,
    /// Node resolvers by the name of their node type.
    pub node_resolvers: HashMap<String, Arc<NodeResolverDispatcher>>,
    /// Checkers by the coordinate of the field that they guard.
    pub field_checkers: ByCoordinate<Arc<CheckerDispatcher>>,
    /// Checkers by the name of the type that they guard.
    pub type_checkers: HashMap<String, Arc<CheckerDispatcher>>,
    /// See `has_selective_resolver`.
    has_selective: OnceLock<bool>,
}
impl DispatcherRegistry {
    /// Whether a resolver of a field or a node wants to know what is selected.
    pub fn has_selective_resolver(&self) -> bool {
        *self.has_selective.get_or_init(|| {
            let mut of_fields = self.field_resolvers.by_type.values().flat_map(HashMap::values);
            of_fields.any(|it| it.resolver.is_selective())
                || self.node_resolvers.values().any(|it| it.resolver.is_selective())
        })
    }
    /// Whether there is no resolver and no checker at all.
    pub fn is_empty(&self) -> bool {
        self.field_resolvers.is_empty()
            && self.node_resolvers.is_empty()
            && self.field_checkers.is_empty()
            && self.type_checkers.is_empty()
    }
}
/// All selection sets of a checker, without the entries that have none.
fn required_by_checker(checker: Option<&Arc<CheckerDispatcher>>) -> RequiredSelections {
    let Some(checker) = checker else { return Vec::new() };
    checker.executor.required_selection_sets().values().flatten().cloned().collect()
}
impl RequiredSelectionSetRegistry for DispatcherRegistry {
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        let Some(dispatcher) = self.field_resolvers.get(type_name, field_name) else { return Vec::new() };
        [&dispatcher.object_selection_set, &dispatcher.query_selection_set].into_iter().flatten().cloned().collect()
    }
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        required_by_checker(self.field_checkers.get(type_name, field_name))
    }
    fn for_type_checker(&self, type_name: &str) -> RequiredSelections {
        required_by_checker(self.type_checkers.get(type_name))
    }
}
