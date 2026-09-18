// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/bootstrap/executionregistry/RequiredSelectionSetSupport.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ProviderVariablesAPIData;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use crate::execution_attribution::ExecutionAttribution;
use crate::selection_set_variable::FromArgumentVariable;
use crate::selection_set_variable::FromObjectFieldVariable;
use crate::selection_set_variable::FromQueryFieldVariable;
use crate::required_selection_set::RequiredSelectionSet;
use crate::required_selection_sets::RequiredSelectionSets;
use crate::selection_set_variable::SelectionSetVariable;
use crate::variables_resolver::VariablesResolver;
use crate::variables_resolver::check_disjoint;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 17
pub struct RequiredSelectionSetSupport {

}

impl RequiredSelectionSetSupport {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build_required_selection_sets(&self, input: AssemblyInput) -> RequiredSelectionSets {
        todo!("translate DestructuringDeclaration at Kotlin line 27");
        if object_selections == None && query_selections == None {
            return RequiredSelectionSets::empty();
        };
        let variable_consumers = todo!("translate CallExpression at Kotlin line 32");
        let variable_producers = todo!("translate CallExpression at Kotlin line 36");
        let unused_variables = variable_producers - variable_consumers;
        todo!("translate CallExpression at Kotlin line 41");
        let variable_resolvers = (provider_resolvers + VariablesResolver::from_selection_set_variables(object_selections, query_selections, variables, false, attribution)).todo!("translate CallExpression at Kotlin line 53").todo!("translate CallExpression at Kotlin line 53");
        todo!("translate NamedFunction at Kotlin line 55");
        return RequiredSelectionSets::new(todo!("translate SafeQualifiedExpression at Kotlin line 58"), todo!("translate SafeQualifiedExpression at Kotlin line 59"));
    }

    pub fn to_selection_set_variable(&self, data: ProviderVariablesAPIData, name: String) -> SelectionSetVariable { todo!("translate WhenExpression at Kotlin line 71") }

    pub fn build_selection_set_variables(&self, object_selections: Option<SelectionsBlockConfig>, query_selections: Option<SelectionsBlockConfig>) -> Vec<SelectionSetVariable> { ((todo!("translate SafeQualifiedExpression at Kotlin line 87").unwrap_or_else(|| vec![])) + (todo!("translate SafeQualifiedExpression at Kotlin line 88").unwrap_or_else(|| vec![]))).todo!("translate CallExpression at Kotlin line 89") }

    pub fn parse_variable_type_entries(&self, entries: Vec<String>) -> HashMap<String, String> { entries.todo!("translate CallExpression at Kotlin line 103").todo!("translate CallExpression at Kotlin line 104") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequiredSelectionSetSupport_AssemblyInput {
    pub object_selections: Option<ParsedSelections>,
    pub query_selections: Option<ParsedSelections>,
    pub variables: Vec<SelectionSetVariable>,
    pub provider_resolvers: Vec<VariablesResolver>,
    pub attribution: Option<ExecutionAttribution>,
}

impl RequiredSelectionSetSupport_AssemblyInput {
    pub fn new(object_selections: Option<ParsedSelections>, query_selections: Option<ParsedSelections>, variables: Vec<SelectionSetVariable>, provider_resolvers: Vec<VariablesResolver>, attribution: Option<ExecutionAttribution>) -> Self {
        Self { object_selections, query_selections, variables, provider_resolvers, attribution }
    }
}
