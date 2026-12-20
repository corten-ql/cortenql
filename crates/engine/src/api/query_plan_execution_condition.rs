//! A condition that is checked right before a query plan runs.
//!
//! A `RequiredSelectionSet` carries one, and the plans built for it inherit it.
use std::sync::{Arc, LazyLock};

use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;

/// Decides right before a query plan runs whether it should. This allows plans to be switched on
/// and off without giving up the cached ones. Closures implement it.
pub trait QueryPlanExecutionCondition: Send + Sync {
    /// The environment is missing if the plan does not run for a field.
    fn should_execute(&self, environment: Option<&dyn CortenQLDataFetchingEnvironment>) -> bool;
}
impl<F: Fn(Option<&dyn CortenQLDataFetchingEnvironment>) -> bool + Send + Sync> QueryPlanExecutionCondition for F {
    fn should_execute(&self, environment: Option<&dyn CortenQLDataFetchingEnvironment>) -> bool {
        self(environment)
    }
}

/// The condition of most plans.
#[derive(Debug, Clone, Copy, Default)]
pub struct AlwaysExecute;
impl QueryPlanExecutionCondition for AlwaysExecute {
    fn should_execute(&self, _environment: Option<&dyn CortenQLDataFetchingEnvironment>) -> bool {
        true
    }
}

/// The shared instance of [`AlwaysExecute`], so that it can be recognized by identity.
pub fn always_execute() -> Arc<dyn QueryPlanExecutionCondition> {
    static ALWAYS: LazyLock<Arc<dyn QueryPlanExecutionCondition>> = LazyLock::new(|| Arc::new(AlwaysExecute));
    ALWAYS.clone()
}
