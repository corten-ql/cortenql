//! The results of the engine, as the public API shows them.
use cortenql_engine::api::execution_result as engine;
use cortenql_engine::api::graphql_error::GraphQLError as EngineError;
use cortenql_engine::api::resolver_error::GraphQLError;
use futures_util::stream::StreamExt;

use crate::api::execution_result::{
    CompletedEntry, ExecutionResult, IncrementalEntry, InitialResult, ObjectIncrementalEntry, OperationResult,
    PendingEntry, StandardResult, UpdateResult,
};

/// The result of a complete execution, with its errors sorted.
pub(crate) fn standard_result(mut result: engine::ExecutionResult) -> StandardResult {
    let errors = sorted(&mut result.errors);
    StandardResult { result, errors }
}

/// The first part of the result, and the updates that follow it.
pub(crate) fn partial_result(result: engine::IncrementalExecutionResult) -> OperationResult {
    let (initial, updates) = initial_result(result);
    let updates = updates.map(|update| Ok(ExecutionResult::Update(update_result(update?))));
    OperationResult::partial(initial, updates.boxed())
}

/// The first part of the result. The updates are separate.
pub(crate) fn initial_result(mut result: engine::IncrementalExecutionResult) -> (InitialResult, engine::UpdateStream) {
    let errors = sorted(&mut result.initial_result.errors);
    let initial = InitialResult {
        errors,
        pending: pending_entries(&result.pending),
        has_next: result.has_next,
        specification: result.to_specification(),
        result: std::mem::take(&mut result.initial_result),
    };
    (initial, result.into_updates())
}

/// One update of an incremental result, with the errors of each entry sorted.
pub(crate) fn update_result(mut update: engine::IncrementalUpdate) -> UpdateResult {
    let mut incremental = Vec::with_capacity(update.incremental.len());
    for entry in &mut update.incremental {
        let engine::IncrementalEntry::Object { errors, sub_path, .. } = entry;
        let errors = sorted(errors);
        let sub_path = sub_path.as_ref().map(|path| path.to_vec());
        incremental.push(IncrementalEntry::Object(ObjectIncrementalEntry { errors, sub_path, entry: entry.clone() }));
    }
    let mut completed = Vec::with_capacity(update.completed.len());
    for entry in &mut update.completed {
        let errors = sorted(&mut entry.errors);
        completed.push(CompletedEntry { errors, entry: entry.clone() });
    }
    UpdateResult { incremental, completed, pending: pending_entries(&update.pending), update }
}

/// Sorts the errors by path and then by message, and gives them as the public API shows them.
fn sorted(errors: &mut [EngineError]) -> Vec<GraphQLError> {
    errors.sort_by_cached_key(|error| {
        let path = error.path.iter().flat_map(|path| path.to_vec()).map(|segment| segment.to_string());
        (path.collect::<Vec<_>>().join("."), error.message.clone())
    });
    let convert = |error: &EngineError| GraphQLError {
        message: error.message.clone(),
        path: error.path.as_ref().map(|path| path.to_vec()),
        locations: error.locations.clone(),
        extensions: error.extensions.clone().unwrap_or_default(),
    };
    errors.iter().map(convert).collect()
}

/// The pending entries of the engine as the public API shows them.
fn pending_entries(entries: &[engine::PendingEntry]) -> Vec<PendingEntry> {
    let convert = |entry: &engine::PendingEntry| PendingEntry { path: entry.path.to_vec(), entry: entry.clone() };
    entries.iter().map(convert).collect()
}
