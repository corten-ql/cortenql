//! Options for the ways a resolver can start more work on its execution context.
use crate::api::caller::Caller;
use crate::api::engine::OperationType;
use crate::api::execution_attribution::ExecutionAttribution;

/// How already resolved fields are completed into a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompleteSelectionSetOptions {
    /// Skips access checks, for example while completing the input of a checker.
    pub bypass_access_checks: bool,
    /// Whether this is a field type plan, which gets its parent step info in a different way.
    pub is_field_type_plan: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolveSelectionSetOptions {
    pub operation_type: OperationType,
    pub attribution: ExecutionAttribution,
}
impl ResolveSelectionSetOptions {
    pub fn mutation() -> Self {
        Self { operation_type: OperationType::Mutation, ..Self::default() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolveRootFieldReferenceOptions {
    /// Applied to query planning and observability.
    pub attribution: ExecutionAttribution,
    /// The resolver that created the reference. The root field is attributed to it, and not to
    /// the resolver that awaits the reference.
    pub caller: Option<Caller>,
}
