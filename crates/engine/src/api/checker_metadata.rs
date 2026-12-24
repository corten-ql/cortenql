//! Describes an access checker to instrumentation. See `CheckerExecutor::checker_metadata`.
/// Describes a checker for instrumentation and observability.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CheckerMetadata {
    /// The name or kind of the checker, such as "Permissions" or "Custom".
    pub checker_name: String,
    /// The type that the checker guards, or the parent type of the field that it guards.
    pub type_name: String,
    /// `None` for a checker attached to a type.
    pub field_name: Option<String>,
}
