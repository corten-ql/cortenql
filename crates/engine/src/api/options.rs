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

/// How selections are executed for a resolver. The default is a query with the default attribution.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolveSelectionSetOptions {
    /// The root type that the selections are on.
    pub operation_type: OperationType,
    /// What the work is attributed to in query planning and observability.
    pub attribution: ExecutionAttribution,
}
impl ResolveSelectionSetOptions {
    /// The options for selections on the mutation type.
    pub fn mutation() -> Self {
        Self { operation_type: OperationType::Mutation, ..Self::default() }
    }
}

/// How a root field reference is resolved.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolveRootFieldReferenceOptions {
    /// Applied to query planning and observability.
    pub attribution: ExecutionAttribution,
    /// The resolver that created the reference. The root field is attributed to it, and not to
    /// the resolver that awaits the reference.
    pub caller: Option<Caller>,
}
