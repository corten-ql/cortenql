//! [`CombinedCheckers`]: the access checks of several factories in one service.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql_engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::JsonMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

/// Has the checks of all these factories. Where several have one, all of them must allow access.
pub(crate) struct CombinedCheckers(pub(crate) Vec<Arc<dyn CheckerExecutorFactory>>);
impl CheckerExecutorFactory for CombinedCheckers {
    fn checker_executor_for_field(
        &self,
        schema: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        let mut checkers = Vec::new();
        for factory in &self.0 {
            checkers.extend(factory.checker_executor_for_field(schema, type_name, field_name)?);
        }
        Ok(combine(checkers))
    }
    fn checker_executor_for_type(
        &self,
        schema: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        let mut checkers = Vec::new();
        for factory in &self.0 {
            checkers.extend(factory.checker_executor_for_type(schema, type_name)?);
        }
        Ok(combine(checkers))
    }
}

/// One checker for all of these. `None` if there are none, which means that nothing is checked.
fn combine(mut checkers: Vec<Arc<dyn CheckerExecutor>>) -> Option<Arc<dyn CheckerExecutor>> {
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
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>> {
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
                    Err(failure) => denials.push(Arc::new(FailedCheck(failure))),
                }
            }
            if denials.is_empty() {
                return Ok(CheckerResult::Success);
            }
            Ok(CheckerResult::Error(Arc::new(Denials(denials))))
        }
        .boxed()
    }
}

/// What the checkers of one field or type said that do not allow access. At least one.
struct Denials(Vec<Arc<dyn CheckerError>>);
impl CheckerError for Denials {
    /// The first one, for the client.
    fn error(&self) -> Throwable {
        self.0[0].error()
    }
    /// A resolver needs the permission of all checkers.
    fn is_error_for_resolver(&self, context: &CheckerResultContext) -> bool {
        self.0.iter().any(|denial| denial.is_error_for_resolver(context))
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        Arc::new(Self(self.0.iter().map(|denial| denial.clone().combine(field_result.clone())).collect()))
    }
}

/// A check that could not be performed. Nobody has access then.
struct FailedCheck(Throwable);
impl CheckerError for FailedCheck {
    fn error(&self) -> Throwable {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, _: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        self
    }
}
