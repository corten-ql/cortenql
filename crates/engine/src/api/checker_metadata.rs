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
impl CheckerMetadata {
    /// `checker:Type.field`, or `checker:Type` for a checker on a type. Used as a tag in metrics.
    pub fn to_tag_string(&self) -> String {
        match &self.field_name {
            Some(field_name) => format!("{}:{}.{field_name}", self.checker_name, self.type_name),
            None => format!("{}:{}", self.checker_name, self.type_name),
        }
    }
}
