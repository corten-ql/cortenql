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

/// The context for one input of a batch resolver. Outside a batch, that is `context` itself. Fails for an
/// input that is not in the batch.
pub fn invocation_context_for<'a>(
    context: &Arc<dyn EngineExecutionContext>,
    selector: impl Into<BatchSelector<'a>>,
) -> Result<Arc<dyn EngineExecutionContext>, Throwable> {
    Ok(context.context_of_input(selector.into())?.unwrap_or_else(|| context.clone()))
}
