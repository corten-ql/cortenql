//! Combines instrumentations. Upstream: `OptimizedChainedInstrumentation`.
//!
//! The first instrumentation is the outermost: it starts before the others and ends after them.
use std::sync::Arc;

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::ExecutionInput;
use crate::runtime::instrumentation::{
    Call, ExecuteRequest, Instrumentation, NoInstrumentation, OperationCall, ResolverCall,
};
use crate::runtime::value::Outcome;

/// An instrumentation that can be shared between requests.
type SharedInstrumentation = Arc<dyn Instrumentation>;

/// Calls all instrumentations, each within the one before it.
pub struct ChainedInstrumentation {
    instrumentations: Vec<SharedInstrumentation>,
}
impl ChainedInstrumentation {
    /// One instrumentation that stands for all of them.
    ///
    /// An empty list gives one that does nothing, and a single instrumentation is returned as it is.
    pub fn of(mut instrumentations: Vec<SharedInstrumentation>) -> SharedInstrumentation {
        match instrumentations.len() {
            0 => Arc::new(NoInstrumentation),
            1 => instrumentations.remove(0),
            _ => Arc::new(Self { instrumentations }),
        }
    }
}

impl Instrumentation for ChainedInstrumentation {
    /// Asks each instrumentation for its instance for the request.
    ///
    /// `None` if all of them are used as they are. Otherwise a new chain of the instances, with the shared
    /// instrumentation in the place of each one that returned `None`.
    fn for_request(&self, input: &ExecutionInput) -> Outcome<Option<SharedInstrumentation>> {
        let for_request: Vec<_> =
            self.instrumentations.iter().map(|each| each.for_request(input)).collect::<Outcome<_>>()?;
        if for_request.iter().all(Option::is_none) {
            return Ok(None);
        }
        let all =
            self.instrumentations.iter().zip(for_request).map(|(shared, own)| own.unwrap_or_else(|| shared.clone()));
        Ok(Some(Self::of(all.collect())))
    }
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        let around = |execute, each: &'a SharedInstrumentation| -> ExecuteRequest<'a> {
            Box::new(move |input| each.around_request(input, execute))
        };
        self.instrumentations.iter().rev().fold(execute, around)(input)
    }
    fn around_operation<'a>(
        &'a self,
        operation: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        self.instrumentations.iter().rev().fold(call, |call, each| each.around_operation(operation, call))
    }
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        self.instrumentations.iter().rev().fold(call, |call, each| each.around_resolver(resolver, call))
    }
}
