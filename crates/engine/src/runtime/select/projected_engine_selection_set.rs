//! A selection set on an object type with an index for lookups.
//!
//! `EngineSelectionSetImpl` searches its list of fields for every question. When it is narrowed
//! to an object type, which is what resolvers mostly work with, it is wrapped in this.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use apollo_compiler::ast::{Argument, Selection};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;

use super::field_selection_directives::FieldSelectionDirectives;
use super::selection_set::{no_selection, EngineSelectionSetImpl, FieldSelection};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, FieldDirectives};
use crate::api::fragment::Fragment;
use crate::api::JsonMap;

/// Selections on an object type, with an index to find them quickly. It equals the selection set it
/// was made from.
///
/// Questions about its own type that the index can answer are answered from it. Everything else
/// goes to the source, so the answers are the same.
#[derive(Clone)]
pub struct ProjectedEngineSelectionSet {
    /// The selections, narrowed to the object type.
    source: EngineSelectionSetImpl,
    index: Arc<Index>,
}
/// Where to find the selections of the source.
struct Index {
    /// Positions in the selections of the source. The first one wins, as in the source. This is only
    /// for finding a selection: the selections below it must be merged over all of them.
    by_result_key: HashMap<Name, usize>,
    /// The names of all selected fields.
    field_names: HashSet<Name>,
}

impl ProjectedEngineSelectionSet {
    /// `source` must be on an object type and only have selections that apply to it.
    pub(crate) fn new(source: EngineSelectionSetImpl) -> Self {
        let mut by_result_key = HashMap::new();
        for (position, selection) in source.field_selections().iter().enumerate() {
            by_result_key.entry(selection.field.response_name().clone()).or_insert(position);
        }
        let field_names = source.field_selections().iter().map(|selection| selection.field.name.clone()).collect();
        Self { source, index: Arc::new(Index { by_result_key, field_names }) }
    }

    /// The selection set that this was made from.
    pub(crate) fn source(&self) -> &EngineSelectionSetImpl {
        &self.source
    }

    /// The first selection with this result key.
    fn find(&self, selection_name: &str) -> Option<&FieldSelection> {
        self.index.by_result_key.get(selection_name).map(|position| &self.source.field_selections()[*position])
    }

    /// Whether the index can answer for this type.
    fn is_indexed(&self, type_name: &str) -> bool {
        *self.source.type_condition() == type_name
    }
}

impl EngineSelectionSet for ProjectedEngineSelectionSet {
    fn type_name(&self) -> &str {
        self.source.type_name()
    }
    fn schema(&self) -> &EngineSchema {
        self.source.schema()
    }
    fn selections(&self) -> Vec<EngineSelection> {
        self.source.selections()
    }
    fn conditionally_excluded_result_keys(&self) -> IndexSet<String> {
        self.source.conditionally_excluded_result_keys()
    }
    fn traversable_selections(&self) -> Vec<EngineSelection> {
        self.source.traversable_selections()
    }
    fn to_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        self.source.to_selection_set()
    }
    fn to_executable_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        self.source.to_executable_selection_set()
    }
    fn add_variables(&self, variables: &JsonMap) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        Ok(Arc::new(Self::new(self.source.with_variables(variables)?)))
    }
    fn to_fragment(&self) -> Result<Fragment, Throwable> {
        self.source.to_fragment()
    }
    fn to_nodelike_selection_set(
        &self,
        node_field_name: &str,
        arguments: &[Node<Argument>],
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        self.source.to_nodelike_selection_set(node_field_name, arguments)
    }
    fn print_as_field_set(&self) -> Result<String, Throwable> {
        self.source.print_as_field_set()
    }
    fn contains_field(&self, type_name: &str, field: &str) -> Result<bool, Throwable> {
        if self.is_indexed(type_name) {
            return Ok(self.index.field_names.contains(field));
        }
        self.source.contains_field(type_name, field)
    }
    fn contains_selection(&self, type_name: &str, selection_name: &str) -> Result<bool, Throwable> {
        if self.is_indexed(type_name) {
            return Ok(self.find(selection_name).is_some());
        }
        self.source.contains_selection(type_name, selection_name)
    }
    fn resolve_selection(&self, type_name: &str, selection_name: &str) -> Result<EngineSelection, Throwable> {
        if self.is_indexed(type_name) {
            let selection = self.find(selection_name).ok_or_else(|| no_selection(selection_name))?;
            return Ok(selection.to_engine_selection());
        }
        self.source.resolve_selection(type_name, selection_name)
    }
    fn requests_type(&self, type_name: &str) -> Result<bool, Throwable> {
        self.source.requests_type(type_name)
    }
    fn selection_set_for_field(&self, type_name: &str, field: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        self.source.selection_set_for_field(type_name, field)
    }
    fn selection_set_for_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        self.source.selection_set_for_selection(type_name, selection_name)
    }
    fn selection_set_for_type(&self, type_name: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        if self.is_indexed(type_name) {
            return Ok(Arc::new(self.clone()));
        }
        self.source.selection_set_for_type(type_name)
    }
    fn is_empty(&self) -> bool {
        self.source.is_empty()
    }
    fn is_transitively_empty(&self) -> Result<bool, Throwable> {
        self.source.is_transitively_empty()
    }
    fn arguments_of_selection(&self, type_name: &str, selection_name: &str) -> Result<Option<Arc<JsonMap>>, Throwable> {
        self.source.arguments_of_selection(type_name, selection_name)
    }
    fn field_directives_of_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Option<Arc<dyn FieldDirectives>>, Throwable> {
        if self.is_indexed(type_name) {
            let selection = self.find(selection_name);
            return Ok(selection.map(|selection| FieldSelectionDirectives::of(&selection.field, self.source.ctx())));
        }
        self.source.field_directives_of_selection(type_name, selection_name)
    }
    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool {
        self.source.is_equal(other)
    }
}
