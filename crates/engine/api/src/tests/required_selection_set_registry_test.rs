// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/RequiredSelectionSetRegistryTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_runtime::required_selection_set_registry::RequiredSelectionSetRegistry;

// Kotlin line 7
pub struct RequiredSelectionSetRegistryTest {

}

impl RequiredSelectionSetRegistryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let reg = RequiredSelectionSetRegistry::empty;
        assert_eq!(vec![], reg.get_required_selection_sets_for_field("Query".to_owned(), "__typename".to_owned()));
        assert_eq!(vec![], reg.get_required_selection_sets_for_field("Foo".to_owned(), "foo".to_owned()));
        assert_eq!(vec![], reg.get_required_selection_sets_for_field("".to_owned(), "".to_owned()));
        assert_eq!(vec![], reg.get_required_selection_sets_for_type("Query".to_owned()));
        assert_eq!(vec![], reg.get_field_resolver_required_selection_sets("Foo".to_owned(), "foo".to_owned()));
        assert_eq!(vec![], reg.get_field_checker_required_selection_sets("Foo".to_owned(), "foo".to_owned()));
    }
}
