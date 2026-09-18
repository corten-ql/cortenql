// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/RequiredSelectionSetRegistry.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;

// Kotlin line 5
pub trait RequiredSelectionSetRegistry {
    fn get_required_selection_sets_for_field(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> {
        return get_field_resolver_required_selection_sets(type_name, field_name) + get_field_checker_required_selection_sets(type_name, field_name);
    }
    fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet>;
    fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet>;
    fn get_required_selection_sets_for_type(&self, type_name: String) -> Vec<RequiredSelectionSet> { get_type_checker_required_selection_sets(type_name) }
    fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet>;
}

pub struct RequiredSelectionSetRegistry_Empty {

}

impl RequiredSelectionSetRegistry_Empty {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_required_selection_sets_for_field(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { vec![] }

    pub fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { vec![] }

    pub fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { vec![] }

    pub fn get_required_selection_sets_for_type(&self, type_name: String) -> Vec<RequiredSelectionSet> { vec![] }

    pub fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet> { vec![] }
}
