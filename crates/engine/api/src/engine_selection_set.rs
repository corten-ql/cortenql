// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineSelectionSet.kt
use std::collections::{HashMap, HashSet};
use crate::fragment::Fragment;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct EngineSelection {
    pub type_condition: String,
    pub field_name: String,
    pub selection_name: String,
}

impl EngineSelection {
    pub fn new(type_condition: String, field_name: String, selection_name: String) -> Self {
        Self { type_condition, field_name, selection_name }
    }
}

// Kotlin line 19
pub trait EngineSelectionSet {
    fn type_(&self) -> String;
    fn schema(&self) -> EngineSchema;
    fn document(&self) -> String { to_fragment().document }
    fn variables(&self) -> HashMap<String, Option<KotlinAny>> { to_fragment().variables.as_map() }
    fn selections(&self) -> Vec<EngineSelection>;
    fn conditionally_excluded_result_keys(&self) -> HashSet<String> { HashSet::new() }
    fn traversable_selections(&self) -> Vec<EngineSelection>;
    fn to_selection_set(&self) -> SelectionSet;
    fn add_variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet;
    fn to_fragment(&self) -> Fragment;
    fn to_nodelike_selection_set(&self, node_field_name: String, arguments: Vec<Argument>) -> EngineSelectionSet;
    fn print_as_field_set(&self) -> String;
    fn contains_field(&self, type_: String, field: String) -> bool;
    fn contains_selection(&self, type_: String, selection_name: String) -> bool;
    fn resolve_selection(&self, type_: String, selection_name: String) -> EngineSelection;
    fn requests_type(&self, type_: String) -> bool;
    fn selection_set_for_field(&self, type_: String, field: String) -> EngineSelectionSet;
    fn selection_set_for_selection(&self, type_: String, selection_name: String) -> EngineSelectionSet;
    fn selection_set_for_type(&self, type_: String) -> EngineSelectionSet;
    fn is_empty(&self) -> bool;
    fn is_transitively_empty(&self) -> bool;
    fn arguments_of_selection(&self, type_: String, selection_name: String) -> Option<HashMap<String, Option<KotlinAny>>>;
    fn field_directives_of_selection(&self, type_: String, selection_name: String) -> Option<FieldDirectives> { None }
}

pub trait EngineSelectionSet_Factory {
    fn engine_selection_set(&self, type_name: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet;
    fn engine_selection_set(&self, selections: ParsedSelections, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet;
    fn engine_selection_set(&self, env: DataFetchingEnvironment) -> Option<EngineSelectionSet>;
}
