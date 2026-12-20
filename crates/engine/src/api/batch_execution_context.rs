//! The context of a batch resolver, whose inputs can come from different places in a request.
//!
//! A resolver that gets several selectors at once asks for the context of each one through
//! [`invocation_context_for`], so that nested work is attributed to the right field.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::field_resolver_executor::FieldSelector;
use crate::api::node_resolver_executor::NodeSelector;

/// One input of a batch resolver.
#[derive(Clone, Copy)]
pub enum BatchSelector<'a> {
    /// An input of a field resolver.
    Field(&'a FieldSelector),
    /// An input of a node resolver.
    Node(&'a NodeSelector),
}
impl<'a> From<&'a FieldSelector> for BatchSelector<'a> {
    fn from(selector: &'a FieldSelector) -> Self {
        Self::Field(selector)
    }
}
impl<'a> From<&'a NodeSelector> for BatchSelector<'a> {
    fn from(selector: &'a NodeSelector) -> Self {
        Self::Node(selector)
    }
}

/// The context of a batch, whose inputs may come from different places in the request.
pub trait BatchExecutionContext: EngineExecutionContext {
    /// The context that the input came from. Fails for an input that is not in the batch.
    fn invocation_context_for(&self, selector: BatchSelector<'_>)
        -> Result<Arc<dyn EngineExecutionContext>, Throwable>;
}

/// The context for one input of a batch resolver. Outside a batch, that is `context` itself.
pub fn invocation_context_for<'a>(
    context: &Arc<dyn EngineExecutionContext>,
    selector: impl Into<BatchSelector<'a>>,
) -> Result<Arc<dyn EngineExecutionContext>, Throwable> {
    match context.as_batch() {
        Some(batch) => batch.invocation_context_for(selector.into()),
        None => Ok(context.clone()),
    }
}
