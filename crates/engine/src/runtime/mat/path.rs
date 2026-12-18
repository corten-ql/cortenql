use apollo_compiler::Name;

use crate::runtime::execution::object_engine_result::Key;

/// The way from an object that was materialized directly to an object below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatPath {
    /// The object type at the start.
    pub root_type: Name,
    /// Empty for the object at the start.
    pub segments: Vec<Segment>,
}

/// One field on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// The object type that the field leads to.
    pub object_type: Name,
    pub key: Key,
    /// The positions of the object if the field gives a list, or nested lists.
    pub indices: Vec<usize>,
}

impl MatPath {
    pub fn root(root_type: Name) -> Self {
        Self { root_type, segments: Vec::new() }
    }
    /// The object type at the end.
    pub fn terminal_type(&self) -> &Name {
        self.segments.last().map_or(&self.root_type, |segment| &segment.object_type)
    }
}
