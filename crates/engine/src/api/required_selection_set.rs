use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use viaduct_errors::throwable::{Throwable, ViaductException};
use viaduct_graphql::parsed_selections::ParsedSelections;

use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::print::print_selections;
use crate::api::query_plan_execution_condition::{always_execute, QueryPlanExecutionCondition};
use crate::api::variables_resolver::VariablesResolver;

/// Unique for every [`RequiredSelectionSet`] of this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequiredSelectionSetId(u64);

/// Selections that a resolver or a checker needs before it runs.
pub struct RequiredSelectionSet {
    id: RequiredSelectionSetId,
    selections: ParsedSelections,
    variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
    for_checker: bool,
    attribution: Option<ExecutionAttribution>,
    execution_condition: Arc<dyn QueryPlanExecutionCondition>,
}
impl RequiredSelectionSet {
    /// With the default attribution, and always executed. Fails with an
    /// [`UnboundVariablesException`] if the selections use a variable that no resolver provides.
    pub fn new(
        selections: ParsedSelections,
        variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
        for_checker: bool,
    ) -> Result<Self, Throwable> {
        let provided: HashSet<String> = variables_resolvers.iter().flat_map(|r| r.variable_names()).collect();
        let references = selections.collect_variable_references();
        let missing: Vec<_> = references.iter().map(|n| n.as_str()).filter(|n| !provided.contains(*n)).collect();
        if !missing.is_empty() {
            return Err(UnboundVariablesException::new(&selections, &missing).into());
        }
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        Ok(Self {
            id: RequiredSelectionSetId(NEXT_ID.fetch_add(1, Ordering::Relaxed)),
            selections,
            variables_resolvers,
            for_checker,
            attribution: Some(ExecutionAttribution::default()),
            execution_condition: always_execute(),
        })
    }
    pub fn with_attribution(mut self, attribution: Option<ExecutionAttribution>) -> Self {
        self.attribution = attribution;
        self
    }
    /// Decides at runtime whether the query plans for these selections execute.
    pub fn with_execution_condition(mut self, condition: Arc<dyn QueryPlanExecutionCondition>) -> Self {
        self.execution_condition = condition;
        self
    }
    pub fn id(&self) -> RequiredSelectionSetId {
        self.id
    }
    pub fn selections(&self) -> &ParsedSelections {
        &self.selections
    }
    pub fn variables_resolvers(&self) -> &[Arc<dyn VariablesResolver>] {
        &self.variables_resolvers
    }
    /// Whether these are for a checker, or for the variables of a checker.
    pub fn for_checker(&self) -> bool {
        self.for_checker
    }
    pub fn attribution(&self) -> Option<&ExecutionAttribution> {
        self.attribution.as_ref()
    }
    pub fn execution_condition(&self) -> &Arc<dyn QueryPlanExecutionCondition> {
        &self.execution_condition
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
    pub object_selections: Option<Arc<RequiredSelectionSet>>,
    pub query_selections: Option<Arc<RequiredSelectionSet>>,
}

/// A [`RequiredSelectionSet`] uses variables that none of its resolvers provides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnboundVariablesException(String);
impl UnboundVariablesException {
    fn new(selections: &ParsedSelections, missing: &[&str]) -> Self {
        Self(format!(
            "Selections contain unresolvable variable references: [{}]\nSelection set:\n{}",
            missing.join(", "),
            print_selections(&selections.selections)
        ))
    }
}
impl fmt::Display for UnboundVariablesException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for UnboundVariablesException {}
impl ViaductException for UnboundVariablesException {}
