//! Where the errors of an execution are collected.
//!
//! `field_completer` adds the errors of fields as it completes them, and `execute` reads them for the
//! result. `ExecutionParameters` share one accumulator, except that a child plan and a deferred group each
//! get their own.
use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_error::PathSegment;

/// Collects the errors of an execution. It keeps only the first error for each path, and errors without a
/// path count as one path. Safe to share between threads.
#[derive(Default)]
pub struct ErrorAccumulator(Mutex<BTreeMap<String, GraphQLError>>);

impl ErrorAccumulator {
    /// Whether no error was added yet.
    pub fn is_empty(&self) -> bool {
        self.0.lock().unwrap().is_empty()
    }
    /// Adds the error, unless there is one with the same path already.
    pub fn add(&self, error: GraphQLError) {
        self.0.lock().unwrap().entry(sort_key(&error)).or_insert(error);
    }
    /// Adds the errors in order, so of two with the same path the first one stays.
    pub fn add_all(&self, errors: impl IntoIterator<Item = GraphQLError>) {
        errors.into_iter().for_each(|error| self.add(error));
    }
    /// The errors so far, sorted by path as text. So index `10` comes before index `2`.
    pub fn to_vec(&self) -> Vec<GraphQLError> {
        self.0.lock().unwrap().values().cloned().collect()
    }
}

/// The path as text, with `/` around each segment. `/` for an error without a path.
fn sort_key(error: &GraphQLError) -> String {
    let segments = error.path.iter().flat_map(|path| path.to_vec());
    segments.fold("/".to_owned(), |key, segment| match segment {
        PathSegment::Key(name) => format!("{key}{name}/"),
        PathSegment::Index(index) => format!("{key}{index}/"),
    })
}
