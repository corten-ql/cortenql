//! Executes a field a second time, to compare the results while a resolver is being replaced.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;

/// The two outcomes of a field that was executed twice.
pub struct ShadowFieldExecutionResults {
    /// The outcome that the client gets.
    pub production: ShadowOutcome,
    /// The outcome of the second execution, which is only compared.
    pub shadow: ShadowOutcome,
}

/// What the resolver gave, before the field is completed.
#[derive(Debug, Clone)]
pub struct ShadowOutcome {
    /// What the resolver returned, or the failure.
    pub raw_value: Result<EngineValue, Throwable>,
    /// The errors that the resolver returned along with the value.
    pub graphql_errors: Vec<GraphQLError>,
}

/// Gets the results if both are there before the request ends. The response does not wait for it.
pub trait ShadowFieldExecutionComparison: Send + Sync {
    /// A failure is only logged. Differences should be reported in another way.
    fn compare(&self, results: &ShadowFieldExecutionResults) -> Result<(), Throwable>;
}
impl<F: Fn(&ShadowFieldExecutionResults) -> Result<(), Throwable> + Send + Sync> ShadowFieldExecutionComparison for F {
    fn compare(&self, results: &ShadowFieldExecutionResults) -> Result<(), Throwable> {
        self(results)
    }
}

impl dyn ShadowFieldExecutionComparison {
    /// One comparison that calls all of these, until one fails.
    pub fn combine(mut comparisons: Vec<Arc<Self>>) -> Option<Arc<Self>> {
        if comparisons.len() < 2 {
            return comparisons.pop();
        }
        Some(Arc::new(move |results: &ShadowFieldExecutionResults| {
            comparisons.iter().try_for_each(|comparison| comparison.compare(results))
        }))
    }
}
