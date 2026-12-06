/// Declares where the value of a variable comes from. Paths are separated by dots.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SelectionSetVariable {
    /// A path into the arguments of the field that uses the variable.
    FromArgument { name: String, value_from_path: String },
    /// A path into the object selections of the field that uses the variable.
    FromObjectField { name: String, value_from_path: String },
    /// A path into the query selections of the field that uses the variable.
    FromQueryField { name: String, value_from_path: String },
}
impl SelectionSetVariable {
    pub fn from_argument(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromArgument { name: name.into(), value_from_path: path.into() }
    }
    pub fn from_object_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromObjectField { name: name.into(), value_from_path: path.into() }
    }
    pub fn from_query_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromQueryField { name: name.into(), value_from_path: path.into() }
    }
    pub fn name(&self) -> &str {
        match self {
            Self::FromArgument { name, .. } | Self::FromObjectField { name, .. } | Self::FromQueryField { name, .. } => {
                name
            }
        }
    }
    pub fn value_from_path(&self) -> &str {
        match self {
            Self::FromArgument { value_from_path, .. }
            | Self::FromObjectField { value_from_path, .. }
            | Self::FromQueryField { value_from_path, .. } => value_from_path,
        }
    }
}
