//! Identifies the resolver on whose behalf the engine does some work.
//!
//! It travels in the `FieldExecutionScope` of the execution context and in the options of a root field
//! reference, for attribution only.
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
    /// The type and the name of the field. `None` for a node resolver.
    pub fn coordinate(&self) -> Option<(&str, &str)> {
        Some((&self.type_name, self.field_name.as_deref()?))
    }
}
