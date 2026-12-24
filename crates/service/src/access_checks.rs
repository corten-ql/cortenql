//! [`CombinedCheckers`]: the access checks of several factories in one service.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql_engine::api::checker_result::CheckerResult;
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
        let checkers = self.0.iter().map(|factory| factory.checker_executor_for_field(schema, type_name, field_name));
        combine(checkers)
    }
    fn checker_executor_for_type(
        &self,
        schema: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        combine(self.0.iter().map(|factory| factory.checker_executor_for_type(schema, type_name)))
    }
}

/// One checker for those that there are. Fails with the first error of a factory.
fn combine(
    checkers: impl Iterator<Item = Result<Option<Arc<dyn CheckerExecutor>>, Throwable>>,
) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
    let mut checkers: Vec<_> = checkers.filter_map(Result::transpose).collect::<Result<_, _>>()?;
    if checkers.len() < 2 {
        return Ok(checkers.pop());
    }
    let required = checkers.iter().enumerate().flat_map(|(position, checker)| {
        let required = checker.required_selection_sets().iter();
        required.map(move |(key, selections)| (unique_key(position, key), selections.clone()))
    });
    let required = required.collect();
    Ok(Some(Arc::new(CombinedChecker { checkers, required })))
}

/// Two checkers can use the same key for different selections.
fn unique_key(position: usize, key: &str) -> String {
    format!("{position}:{key}")
}

/// Runs its checkers one after the other, until one does not allow access.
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
            for (position, checker) in self.checkers.iter().enumerate() {
                let keys = checker.required_selection_sets().keys();
                let own = keys.map(|key| (key.clone(), object_data[&unique_key(position, key)].clone())).collect();
                let result = checker.execute(arguments, &own, context, checker_type).await?;
                if result.as_error().is_some() {
                    return Ok(result);
                }
            }
            Ok(CheckerResult::Success)
        }
        .boxed()
    }
}
