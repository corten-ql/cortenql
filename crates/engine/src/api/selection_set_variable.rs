//! The declaration of a variable of required selections: its name and where its value comes from.
//!
//! `variables_resolver::from_selection_set_variables` turns declarations into resolvers.
/// Declares where the value of a variable comes from. Paths are separated by dots.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SelectionSetVariable {
    /// A path into the arguments of the field that uses the variable.
    FromArgument {
        /// The name of the variable, without `$`.
        name: String,
        /// The path to the value, separated by dots.
        value_from_path: String,
    },
    /// A path into the object selections of the field that uses the variable.
    FromObjectField {
        /// The name of the variable, without `$`.
        name: String,
        /// The path to the value, separated by dots.
        value_from_path: String,
    },
    /// A path into the query selections of the field that uses the variable.
    FromQueryField {
        /// The name of the variable, without `$`.
        name: String,
        /// The path to the value, separated by dots.
        value_from_path: String,
    },
}
impl SelectionSetVariable {
    /// A variable whose value is at `path` in the arguments of the field.
    pub fn from_argument(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromArgument { name: name.into(), value_from_path: path.into() }
    }
    /// A variable whose value is at `path` in the object selections of the field.
    pub fn from_object_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromObjectField { name: name.into(), value_from_path: path.into() }
    }
    /// A variable whose value is at `path` in the query selections of the field.
    pub fn from_query_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self::FromQueryField { name: name.into(), value_from_path: path.into() }
    }
    /// The name of the variable, without `$`.
    pub fn name(&self) -> &str {
        match self {
            Self::FromArgument { name, .. }
            | Self::FromObjectField { name, .. }
            | Self::FromQueryField { name, .. } => name,
        }
    }
    /// The path to the value, separated by dots.
    pub fn value_from_path(&self) -> &str {
        match self {
            Self::FromArgument { value_from_path, .. }
            | Self::FromObjectField { value_from_path, .. }
            | Self::FromQueryField { value_from_path, .. } => value_from_path,
        }
    }
}
