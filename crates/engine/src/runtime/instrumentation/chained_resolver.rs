//! Combines resolver instrumentations.
//!
//! [`ChainedResolverInstrumentation`] implements `CortenQLResolverInstrumentation` over a list. The first
//! instrumentation is the outermost wrapper.
use std::sync::Arc;

use crate::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, InstrumentExecuteResolverParameters, ResolverFunction,
};

/// Calls several instrumentations. Each wraps what the next ones make of a function.
pub struct ChainedResolverInstrumentation {
    /// The parts, outermost first.
    pub instrumentations: Vec<Arc<dyn CortenQLResolverInstrumentation>>,
}

impl CortenQLResolverInstrumentation for ChainedResolverInstrumentation {
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        parameters: &'a InstrumentExecuteResolverParameters,
    ) -> ResolverFunction<'a> {
        let innermost_first = self.instrumentations.iter().rev();
        innermost_first.fold(resolver, |next, each| each.instrument_resolver_execution(next, parameters))
    }
}
