//! What a field resolver declares about the variables of its required selections.
//!
//! `FieldResolverExecutor` returns these. `variables_resolver` has the resolvers that produce the values.

use apollo_compiler::collections::IndexMap;

/// Variables that come from arguments, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromArgumentDefinitions {
    /// The path into the arguments, separated by dots, by the name of the variable.
    pub variables: IndexMap<String, String>,
}
impl VariableFromArgumentDefinitions {
    /// The names of the variables, in the order of their declaration.
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}

/// Variables that come from selected fields, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromFieldDefinitions {
    /// The path through the selections, separated by dots, by the name of the variable.
    pub variables: IndexMap<String, String>,
}
impl VariableFromFieldDefinitions {
    /// The names of the variables, in the order of their declaration.
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}
