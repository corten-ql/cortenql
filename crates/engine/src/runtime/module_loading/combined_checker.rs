//! [`combine`]: several access checks for the same field or type become one.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::Error;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use crate::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::JsonMap;

/// One checker for all of these, which must all allow access. `None` if there are none: then nothing is checked.
pub(super) fn combine(mut checkers: Vec<Arc<dyn CheckerExecutor>>) -> Option<Arc<dyn CheckerExecutor>> {
    if checkers.len() < 2 {
        return checkers.pop();
    }
    let mut required = CheckerSelectionSets::default();
    for (position, checker) in checkers.iter().enumerate() {
        for (key, selections) in checker.required_selection_sets() {
            required.insert(unique_key(position, key), selections.clone());
        }
    }
    Some(Arc::new(CombinedChecker { checkers, required }))
}

/// Two checkers can use the same key for different selections.
fn unique_key(position: usize, key: &str) -> String {
    format!("{position}:{key}")
}

/// Runs its checkers one after the other. All of them, because each can treat resolvers in another way.
struct CombinedChecker {
    checkers: Vec<Arc<dyn CheckerExecutor>>,
    /// The selections of all checkers, by their [`unique_key`].
    required: CheckerSelectionSets,
}
impl CheckerExecutor for CombinedChecker {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Error>> {
        async move {
            let mut denials = Vec::new();
            for (position, checker) in self.checkers.iter().enumerate() {
                // The checker knows its data by its own keys.
                let mut own_data = IndexMap::default();
                for key in checker.required_selection_sets().keys() {
                    own_data.insert(key.clone(), object_data[&unique_key(position, key)].clone());
                }
                match checker.execute(arguments, &own_data, context, checker_type).await {
                    Ok(CheckerResult::Success) => {}
                    Ok(CheckerResult::Error(denial)) => denials.push(denial),
                    Err(failure) => denials.push(Arc::new(FailedCheck { failure })),
                }
            }
            if denials.is_empty() {
                return Ok(CheckerResult::Success);
            }
            Ok(CheckerResult::Error(Arc::new(Denials { denials })))
        }
        .boxed()
    }
}

/// What the checkers of one field or type said that do not allow access. At least one.
struct Denials {
    denials: Vec<Arc<dyn CheckerError>>,
}
impl CheckerError for Denials {
    /// The first one, for the client.
    fn error(&self) -> Error {
        self.denials[0].error()
    }
    /// A resolver needs the permission of all checkers.
    fn is_error_for_resolver(&self, context: &CheckerResultContext) -> bool {
        self.denials.iter().any(|denial| denial.is_error_for_resolver(context))
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        Arc::new(Self {
            denials: self.denials.iter().map(|denial| denial.clone().combine(field_result.clone())).collect(),
        })
    }
}

/// A check that could not be performed. Nobody has access then.
struct FailedCheck {
    failure: Error,
}
impl CheckerError for FailedCheck {
    fn error(&self) -> Error {
        self.failure.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, _: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        self
    }
}
