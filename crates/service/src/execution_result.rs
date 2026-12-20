//! The results of the engine, as the public API shows them.
use std::sync::Arc;

use cortenql_engine::api::execution_result as engine;
use cortenql_engine::api::graphql_error::GraphQLError as EngineError;
use cortenql_engine::api::resolver_error::{GraphQLError, PathSegment};
use cortenql_engine::api::JsonMap;

use crate::api::execution_result::{
    CompletedEntry, IncrementalEntry, InitialResult, ObjectIncrementalEntry, PendingEntry, StandardResult, UpdateResult,
};

/// The result of a complete execution, with its errors sorted.
pub(crate) fn standard_result(mut result: engine::ExecutionResult) -> Arc<dyn StandardResult> {
    let errors = sorted(&mut result.errors);
    Arc::new(Standard { result, errors })
}

/// The first part of the result. The updates are separate.
pub(crate) fn initial_result(
    mut result: engine::IncrementalExecutionResult,
) -> (Arc<dyn InitialResult>, engine::UpdateStream) {
    let errors = sorted(&mut result.initial_result.errors);
    let initial = Initial {
        errors,
        pending: pending_entries(&result.pending),
        has_next: result.has_next,
        specification: result.to_specification(),
        result: std::mem::take(&mut result.initial_result),
    };
    (Arc::new(initial), result.into_updates())
}

/// One update of an incremental result, with the errors of each entry sorted.
pub(crate) fn update_result(mut update: engine::IncrementalUpdate) -> Arc<dyn UpdateResult> {
    let incremental = update.incremental.iter_mut().map(|entry| {
        let engine::IncrementalEntry::Object { errors, sub_path, .. } = entry;
        let errors = sorted(errors);
        let sub_path = sub_path.as_ref().map(|path| path.to_vec());
        IncrementalEntry::Object(Arc::new(Object { errors, sub_path, entry: entry.clone() }))
    });
    let incremental = incremental.collect();
    let completed = update.completed.iter_mut().map(|entry| -> Arc<dyn CompletedEntry> {
        let errors = sorted(&mut entry.errors);
        Arc::new(Completed { errors, entry: entry.clone() })
    });
    let completed = completed.collect();
    Arc::new(Update { incremental, completed, pending: pending_entries(&update.pending), update })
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
fn pending_entries(entries: &[engine::PendingEntry]) -> Vec<Arc<dyn PendingEntry>> {
    let convert = |entry: &engine::PendingEntry| -> Arc<dyn PendingEntry> {
        Arc::new(Pending { path: entry.path.to_vec(), entry: entry.clone() })
    };
    entries.iter().map(convert).collect()
}

/// A complete result of the engine with its sorted errors.
struct Standard {
    result: engine::ExecutionResult,
    errors: Vec<GraphQLError>,
}
impl StandardResult for Standard {
    fn data(&self) -> Option<&JsonMap> {
        self.result.data.as_ref()
    }
    fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    fn is_data_present(&self) -> bool {
        self.result.is_data_present
    }
    fn extensions(&self) -> Option<&JsonMap> {
        self.result.extensions.as_ref()
    }
    fn to_specification(&self) -> JsonMap {
        self.result.to_specification()
    }
}

/// The initial result of the engine. The response format is computed before the updates are split off.
struct Initial {
    result: engine::ExecutionResult,
    errors: Vec<GraphQLError>,
    pending: Vec<Arc<dyn PendingEntry>>,
    has_next: bool,
    specification: JsonMap,
}
impl InitialResult for Initial {
    fn data(&self) -> Option<&JsonMap> {
        self.result.data.as_ref()
    }
    fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    fn extensions(&self) -> Option<&JsonMap> {
        self.result.extensions.as_ref()
    }
    fn has_next(&self) -> bool {
        self.has_next
    }
    fn pending(&self) -> &[Arc<dyn PendingEntry>] {
        &self.pending
    }
    fn to_specification(&self) -> JsonMap {
        self.specification.clone()
    }
}

/// An update of the engine with its converted entries.
struct Update {
    update: engine::IncrementalUpdate,
    incremental: Vec<IncrementalEntry>,
    completed: Vec<Arc<dyn CompletedEntry>>,
    pending: Vec<Arc<dyn PendingEntry>>,
}
impl UpdateResult for Update {
    fn has_next(&self) -> bool {
        self.update.has_next
    }
    fn incremental(&self) -> &[IncrementalEntry] {
        &self.incremental
    }
    fn completed(&self) -> &[Arc<dyn CompletedEntry>] {
        &self.completed
    }
    fn pending(&self) -> &[Arc<dyn PendingEntry>] {
        &self.pending
    }
    fn to_specification(&self) -> JsonMap {
        self.update.to_specification()
    }
}

/// A pending entry of the engine with its path as a list of segments.
struct Pending {
    entry: engine::PendingEntry,
    path: Vec<PathSegment>,
}
impl PendingEntry for Pending {
    fn id(&self) -> &str {
        &self.entry.id
    }
    fn path(&self) -> &[PathSegment] {
        &self.path
    }
    fn label(&self) -> Option<&str> {
        self.entry.label.as_deref()
    }
    fn to_specification(&self) -> JsonMap {
        self.entry.to_specification()
    }
}

/// An incremental entry of the engine for the fields of an object.
struct Object {
    entry: engine::IncrementalEntry,
    errors: Vec<GraphQLError>,
    sub_path: Option<Vec<PathSegment>>,
}
impl ObjectIncrementalEntry for Object {
    fn id(&self) -> &str {
        self.entry.id()
    }
    fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    fn data(&self) -> &JsonMap {
        let engine::IncrementalEntry::Object { data, .. } = &self.entry;
        data
    }
    fn sub_path(&self) -> Option<&[PathSegment]> {
        self.sub_path.as_deref()
    }
    fn to_specification(&self) -> JsonMap {
        self.entry.to_specification()
    }
}

/// A completed entry of the engine with its sorted errors.
struct Completed {
    entry: engine::CompletedEntry,
    errors: Vec<GraphQLError>,
}
impl CompletedEntry for Completed {
    fn id(&self) -> &str {
        &self.entry.id
    }
    fn errors(&self) -> &[GraphQLError] {
        &self.errors
    }
    fn to_specification(&self) -> JsonMap {
        self.entry.to_specification()
    }
}
