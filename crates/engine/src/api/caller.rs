//! Identifies the resolver on whose behalf the engine does some work.
//!
//! It travels in the `FieldExecutionScope` of the execution context and in the options of a root field
//! reference, for attribution only.
use crate::api::coordinate::CoordinateRef;

/// The resolver that caused an execution to run.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Caller {
    /// `None` when the resolver has no module metadata.
    pub module_name: Option<String>,
    /// The parent type of a field resolver, or the type of a node resolver.
    pub type_name: String,
    /// `None` for a node resolver, which resolves a whole type.
    pub field_name: Option<String>,
}
impl Caller {
    /// The field that the resolver is for. `None` for a node resolver.
    pub fn coordinate(&self) -> Option<CoordinateRef<'_>> {
        Some(CoordinateRef { type_name: &self.type_name, field_name: self.field_name.as_deref()? })
    }
}
