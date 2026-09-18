// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/RequiredSelectionSetTestUtils.kt
use std::collections::{HashMap, HashSet};
use crate::required_selection_set::RequiredSelectionSet;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 7
pub fn is_equal_to(receiver: RequiredSelectionSet, other: Option<RequiredSelectionSet>) -> bool {
    if other == None { return false };
    if todo!("translate BinaryExpression at Kotlin line 12") { return true };
    return ParsedSelections::equals(self.selections, other.selections) && self.variables_resolvers == other.variables_resolvers && self.for_checker == other.for_checker && self.attribution == other.attribution && self.execution_condition == other.execution_condition;
}

// Kotlin line 21
pub fn assert_required_selection_set_equals(expected: Option<RequiredSelectionSet>, actual: Option<RequiredSelectionSet>) {
    if expected == None && actual == None { return };
    if expected == None { todo!("map exception to Result at Kotlin line 26") };
    if actual == None { todo!("map exception to Result at Kotlin line 27") };
    if !actual.is_equal_to(expected) {
        todo!("map exception to Result at Kotlin line 30");
    };
}

// Kotlin line 40
pub fn assert_required_selection_set_list_equals(expected: Vec<RequiredSelectionSet>, actual: Vec<RequiredSelectionSet>) {
    if actual.len() != expected.len() {
        todo!("map exception to Result at Kotlin line 45");
    };
    expected.zip(actual).todo!("translate CallExpression at Kotlin line 48");
}

// Kotlin line 57
fn format_required_selection_set(rss: RequiredSelectionSet) -> String {
    return todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent();
}
