//! Required selection sets: the selections that a resolver or a checker declares it needs.
//!
//! The engine builds a query plan for each and resolves it before the resolver runs.
//! `required_selection_set_support` builds them from what a resolver declares.
use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::VariableDefinition;
use apollo_compiler::Schema;
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::variable_usages::collect_variable_definitions;

use crate::api::errors::GraphQLBuildError;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::print::print_selections;
use crate::api::variables_resolver::VariablesResolver;

/// Unique for every [`RequiredSelectionSet`] of this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequiredSelectionSetId(u64);

/// Selections that a resolver or a checker needs before it runs.
pub struct RequiredSelectionSet {
    /// Identifies this set. Two sets are equal if they have the same id.
    pub id: RequiredSelectionSetId,
    /// The selections, with the type that they are on and their fragments.
    pub selections: ParsedSelections,
    /// The resolvers that provide the variables of the selections.
    pub variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
    /// Whether these are for a checker, or for the variables of a checker.
    pub for_checker: bool,
    /// What the query plans for these selections are attributed to.
    pub attribution: Option<ExecutionAttribution>,
    /// See [`variable_definitions`](Self::variable_definitions).
    variable_definitions: OnceLock<Result<Vec<VariableDefinition>, Error>>,
}
impl RequiredSelectionSet {
    /// With the default attribution. Fails if the selections use a variable that no resolver provides.
    pub fn new(
        selections: ParsedSelections,
        variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
        for_checker: bool,
    ) -> Result<Self, Error> {
        let provided: HashSet<String> = variables_resolvers.iter().flat_map(|r| r.variable_names()).collect();
        let references = selections.collect_variable_references();
        let missing: Vec<_> = references.iter().map(|n| n.as_str()).filter(|n| !provided.contains(*n)).collect();
        if !missing.is_empty() {
            let message = format!(
                "Selections contain unresolvable variable references: [{}]\nSelection set:\n{}",
                missing.join(", "),
                print_selections(&selections.selections)
            );
            return Err(GraphQLBuildError::because(message).into());
        }
        Ok(Self::of_checked(selections, variables_resolvers, for_checker))
    }
    /// Like [`new`](Self::new), for selections that are known to use only variables of these resolvers.
    pub(super) fn of_checked(
        selections: ParsedSelections,
        variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
        for_checker: bool,
    ) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        Self {
            id: RequiredSelectionSetId(NEXT_ID.fetch_add(1, Ordering::Relaxed)),
            selections,
            variables_resolvers,
            for_checker,
            attribution: Some(ExecutionAttribution::default()),
            variable_definitions: OnceLock::new(),
        }
    }
    /// The variables that the selections use, with the types that they have there. Found at the first call, for the
    /// schema of the engine. Fails if a variable is used with types that do not fit.
    pub(crate) fn variable_definitions(&self, schema: &Schema) -> Result<&[VariableDefinition], Error> {
        let find = || {
            let ParsedSelections { type_name, selections, fragments } = &self.selections;
            collect_variable_definitions(AstNode::SelectionSet(selections), schema, type_name, fragments)
        };
        self.variable_definitions.get_or_init(find).as_deref().map_err(Clone::clone)
    }
    /// What the query plans for these selections are attributed to. `None` removes the attribution.
    pub fn with_attribution(mut self, attribution: Option<ExecutionAttribution>) -> Self {
        self.attribution = attribution;
        self
    }
}
/// Compares by identity, as upstream.
impl PartialEq for RequiredSelectionSet {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for RequiredSelectionSet {}
impl fmt::Debug for RequiredSelectionSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequiredSelectionSet")
            .field("id", &self.id.0)
            .field("selections", &self.selections.to_string())
            .field("for_checker", &self.for_checker)
            .field("attribution", &self.attribution)
            .finish_non_exhaustive()
    }
}

/// The selections that a resolver requires on its parent object and on the query type.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RequiredSelectionSets {
    /// The selections on the parent object of the field.
    pub object_selections: Option<Arc<RequiredSelectionSet>>,
    /// The selections on the query type.
    pub query_selections: Option<Arc<RequiredSelectionSet>>,
}
