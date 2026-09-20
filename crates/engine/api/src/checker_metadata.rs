/// Describes a checker for instrumentation and observability.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CheckerMetadata {
    /// The name or kind of the checker, such as "Himeji" or "Custom".
    pub checker_name: String,
    pub type_name: String,
    /// `None` for a checker attached to a type.
    pub field_name: Option<String>,
}
impl CheckerMetadata {
    pub fn to_tag_string(&self) -> String {
        match &self.field_name {
            Some(field_name) => format!("{}:{}.{field_name}", self.checker_name, self.type_name),
            None => format!("{}:{}", self.checker_name, self.type_name),
        }
    }
}
