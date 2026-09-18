// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/MockRequiredSelectionSetRegistry.kt
use std::collections::{HashMap, HashSet};
use crate::coordinate::Coordinate;
use crate::required_selection_set::RequiredSelectionSet;
use crate::variables_resolver::VariablesResolver;
use vd_engine_runtime::required_selection_set_registry::RequiredSelectionSetRegistry;

// Kotlin line 8
pub struct MockRequiredSelectionSetRegistry {
    pub entries: Vec<RequiredSelectionSetEntry>,
}

impl MockRequiredSelectionSetRegistry {
    pub fn new(entries: Vec<RequiredSelectionSetEntry>) -> Self {
        Self { entries }
    }

    pub fn plus(&self, other: MockRequiredSelectionSetRegistry) -> MockRequiredSelectionSetRegistry { MockRequiredSelectionSetRegistry::new(other.entries + self.entries) }

    pub fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { self.entries.filter_is_instance().todo!("translate CallExpression at Kotlin line 77").todo!("translate CallExpression at Kotlin line 78") }

    pub fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { self.entries.filter_is_instance().todo!("translate CallExpression at Kotlin line 86").todo!("translate CallExpression at Kotlin line 87") }

    pub fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet> { self.entries.filter_is_instance().todo!("translate CallExpression at Kotlin line 92").todo!("translate CallExpression at Kotlin line 93") }
}

pub struct MockRequiredSelectionSetRegistry_RequiredSelectionSetEntry {
    pub selections_type: String,
    pub selections_string: String,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub rss: RequiredSelectionSet,
}

impl MockRequiredSelectionSetRegistry_RequiredSelectionSetEntry {
    pub fn new() -> Self {
        Self { selections_type: todo!("derive property at Kotlin line 12"), selections_string: todo!("derive property at Kotlin line 13"), variables_resolvers: todo!("derive property at Kotlin line 14"), rss: todo!("derive property at Kotlin line 16") }
    }
}

pub struct MockRequiredSelectionSetRegistry_FieldEntry {
    pub coord: Coordinate,
}

impl MockRequiredSelectionSetRegistry_FieldEntry {
    pub fn new(coord: Coordinate) -> Self {
        Self { coord }
    }
}

pub struct MockRequiredSelectionSetRegistry_FieldResolverEntry {
    pub coord: Coordinate,
    pub selections_type: String,
    pub selections_string: String,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub rss: RequiredSelectionSet,
}

impl MockRequiredSelectionSetRegistry_FieldResolverEntry {
    pub fn new(coord: Coordinate, selections_type: String, selections_string: String, variables_resolvers: Vec<VariablesResolver>) -> Self {
        Self { coord, selections_type, selections_string, variables_resolvers, rss: todo!("derive property at Kotlin line 35") }
    }
}

pub struct MockRequiredSelectionSetRegistry_FieldCheckerEntry {
    pub coord: Coordinate,
    pub selections_type: String,
    pub selections_string: String,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub rss: RequiredSelectionSet,
}

impl MockRequiredSelectionSetRegistry_FieldCheckerEntry {
    pub fn new(coord: Coordinate, selections_type: String, selections_string: String, variables_resolvers: Vec<VariablesResolver>) -> Self {
        Self { coord, selections_type, selections_string, variables_resolvers, rss: todo!("derive property at Kotlin line 49") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MockRequiredSelectionSetRegistry_TypeCheckerEntry {
    pub type_name: String,
    pub selections_type: String,
    pub selections_string: String,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub rss: RequiredSelectionSet,
}

impl MockRequiredSelectionSetRegistry_TypeCheckerEntry {
    pub fn new(type_name: String, selections_type: String, selections_string: String, variables_resolvers: Vec<VariablesResolver>) -> Self {
        Self { type_name, selections_type, selections_string, variables_resolvers, rss: todo!("derive property at Kotlin line 63") }
    }
}

pub struct MockRequiredSelectionSetRegistry_Companion {
    pub empty: MockRequiredSelectionSetRegistry,
}

impl MockRequiredSelectionSetRegistry_Companion {
    pub fn new() -> Self {
        Self { empty: MockRequiredSelectionSetRegistry::new() }
    }

    pub fn builder(&self) -> Builder { Builder::new() }
}

pub struct MockRequiredSelectionSetRegistry_Companion_Builder {
    entries: Inferred,
}

impl MockRequiredSelectionSetRegistry_Companion_Builder {
    pub fn new() -> Self {
        Self { entries: vec![] }
    }

    pub fn add(&self, entry: RequiredSelectionSetEntry) -> Builder { self.todo!("translate CallExpression at Kotlin line 102") }

    pub fn field_resolver_entry(&self, coord: Coordinate, selections_string: String, variables_resolvers: Vec<VariablesResolver>) -> Builder { field_resolver_entry_for_type(coord.first, coord, selections_string, variables_resolvers) }

    pub fn field_resolver_entry_for_type(&self, selections_type: String, coord: Coordinate, selections_string: String, variables_resolvers: Vec<VariablesResolver>) -> Builder { add(FieldResolverEntry::new(coord, selections_type, selections_string, variables_resolvers.to_list())) }

    pub fn field_checker_entry(&self, coord: Coordinate, selections_string: String, variables_resolvers: Vec<VariablesResolver>, selections_type: String) -> Builder { add(FieldCheckerEntry::new(coord, selections_type, selections_string, variables_resolvers)) }

    pub fn type_checker_entry(&self, type_name: String, selections_string: String, variables_resolvers: Vec<VariablesResolver>, selections_type: String) -> Builder { add(TypeCheckerEntry::new(type_name, selections_type, selections_string, variables_resolvers)) }

    pub fn build(&self) -> MockRequiredSelectionSetRegistry { MockRequiredSelectionSetRegistry::new(self.entries) }
}
