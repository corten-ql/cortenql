use std::hash::{Hash, Hasher};
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use futures_util::future::BoxFuture;
use viaduct_errors::throwable::Throwable;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;

/// One input of a node resolver. Kotlin: `NodeResolverExecutor.Selector`.
#[derive(Clone)]
pub struct NodeSelector {
    /// The serialized global ID.
    pub id: String,
    pub selections: Arc<dyn EngineSelectionSet>,
}
impl PartialEq for NodeSelector {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && *self.selections == *other.selections
    }
}
impl Eq for NodeSelector {}
/// Leaves out the selections, because hashing them would go through a whole tree.
impl Hash for NodeSelector {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

pub type NodeResults = IndexMap<NodeSelector, Result<Arc<dyn EngineObjectData>, Throwable>>;

/// Runs a node resolver function written by a tenant.
pub trait NodeResolverExecutor: Send + Sync {
    /// The node type that this resolves.
    fn type_name(&self) -> &str;
    fn metadata(&self) -> &ResolverMetadata;
    fn is_batching(&self) -> bool;
    /// Whether the result depends on the selections. If so, a cached result can be reused only for
    /// the same selections, and otherwise for any request with the same ID.
    fn is_selective(&self) -> bool;
    /// Resolves the selectors, each to its own result. The rules of
    /// [`batch_resolve`](crate::api::field_resolver_executor::FieldResolverExecutor::batch_resolve) apply.
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation_context: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<NodeResults, Throwable>>;
}
