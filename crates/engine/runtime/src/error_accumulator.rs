use std::collections::BTreeMap;
use std::sync::Mutex;

use vd_engine_api::graph_ql_error::GraphQLError;
use vd_service_api::graph_ql_error::PathSegment;

/// Collects the errors of an execution. It keeps only the first error for each path.
#[derive(Default)]
pub struct ErrorAccumulator(Mutex<BTreeMap<String, GraphQLError>>);

impl ErrorAccumulator {
    pub fn is_empty(&self) -> bool {
        self.0.lock().unwrap().is_empty()
    }
    pub fn add(&self, error: GraphQLError) {
        self.0.lock().unwrap().entry(sort_key(&error)).or_insert(error);
    }
    pub fn add_all(&self, errors: impl IntoIterator<Item = GraphQLError>) {
        errors.into_iter().for_each(|error| self.add(error));
    }
    /// Sorted by path, as text.
    pub fn to_vec(&self) -> Vec<GraphQLError> {
        self.0.lock().unwrap().values().cloned().collect()
    }
}

fn sort_key(error: &GraphQLError) -> String {
    let segments = error.path.iter().flat_map(|path| path.to_vec());
    segments.fold("/".to_owned(), |key, segment| match segment {
        PathSegment::Key(name) => format!("{key}{name}/"),
        PathSegment::Index(index) => format!("{key}{index}/"),
    })
}
