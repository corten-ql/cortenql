//! The path of a value in the response, as a list that shares its parents.
use std::fmt;
use std::sync::Arc;

use serde_json::Value;

use crate::api::resolver_error::PathSegment;

/// Where in the response a value is. Cheap to clone and to extend, since paths share their parents.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ResultPath {
    end: Option<Arc<Step>>,
}

/// The last segment of a path and the path before it.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Step {
    parent: ResultPath,
    segment: PathSegment,
}

impl ResultPath {
    /// The path of the whole response.
    pub fn root() -> Self {
        Self::default()
    }
    /// This path extended by a field or a list index.
    pub fn segment(&self, segment: impl Into<PathSegment>) -> Self {
        Self { end: Some(Arc::new(Step { parent: self.clone(), segment: segment.into() })) }
    }
    /// Whether this is the path of the whole response.
    pub fn is_root(&self) -> bool {
        self.end.is_none()
    }
    /// `None` for the root.
    pub fn parent(&self) -> Option<&Self> {
        self.end.as_deref().map(|step| &step.parent)
    }
    /// `None` for the root.
    pub fn last(&self) -> Option<&PathSegment> {
        self.end.as_deref().map(|step| &step.segment)
    }
    /// The number of fields on the path. List indexes do not count.
    pub fn level(&self) -> usize {
        self.steps().filter(|segment| matches!(segment, PathSegment::Key(_))).count()
    }
    /// The segments from the root to the last one.
    pub fn to_vec(&self) -> Vec<PathSegment> {
        let mut segments: Vec<_> = self.steps().cloned().collect();
        segments.reverse();
        segments
    }
    /// The path as it appears in a response.
    pub fn to_json(&self) -> Value {
        Value::Array(self.to_vec().iter().map(Value::from).collect())
    }
    /// From the last segment to the first.
    fn steps(&self) -> impl Iterator<Item = &PathSegment> {
        std::iter::successors(self.end.as_deref(), |step| step.parent.end.as_deref()).map(|step| &step.segment)
    }
}

impl<S: Into<PathSegment>> FromIterator<S> for ResultPath {
    fn from_iter<I: IntoIterator<Item = S>>(segments: I) -> Self {
        segments.into_iter().fold(Self::root(), |path, segment| path.segment(segment))
    }
}

/// For example `/users[0]/name`.
impl fmt::Display for ResultPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_vec().iter().try_for_each(|segment| match segment {
            PathSegment::Key(key) => write!(f, "/{key}"),
            PathSegment::Index(index) => write!(f, "[{index}]"),
        })
    }
}
