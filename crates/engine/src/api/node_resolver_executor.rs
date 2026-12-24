//! The executor of a node resolver: the engine's view of a module's function that loads nodes by ID.
//!
//! The counterpart for fields is `field_resolver_executor`.
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::resolver_metadata::ResolverMetadata;

/// One input of a node resolver. Kotlin: `NodeResolverExecutor.Selector`.
#[derive(Clone)]
pub struct NodeSelector {
    /// The serialized global ID.
    pub id: String,
    /// What the engine needs of the node. A selective resolver may return only these fields.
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

/// The result of a batch: one entry for every selector.
pub type NodeResults = IndexMap<NodeSelector, Result<Arc<dyn EngineObjectData>, Throwable>>;

/// Runs a node resolver function written by a module.
pub trait NodeResolverExecutor: Send + Sync {
    /// The node type that this resolves.
    fn type_name(&self) -> &str;
    /// Describes the resolver to instrumentation and error reporting.
    fn metadata(&self) -> &ResolverMetadata;
    /// Whether [`resolve`](Self::resolve) accepts more than one selector.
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
