//! Whether the value of a variable can be used at some place.
//!
//! `variable_validators` uses this to compare the type that a variable gets its value from with the type of each
//! argument or input field where the variable is used.
use std::fmt;

use apollo_compiler::ast::Type;
use cortenql_graphql::variable_usages::VariableUsageInfo;

/// A type, with what else decides whether null can occur or is acceptable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TypeInfo {
    /// The declared type.
    pub graphql_type: Type,
    /// Whether the value is reached through a path that may contain null.
    pub nullable_traversal_path: bool,
    /// Whether a default argument or input field value can take the place of the value. That only happens if there is no
    /// value at all. A null does not become the default.
    pub has_default: bool,
}
impl TypeInfo {
    /// The type alone: not reached through a nullable path, and without a default.
    pub fn new(graphql_type: Type) -> Self {
        Self { graphql_type, nullable_traversal_path: false, has_default: false }
    }
    /// Whether the value can be null, by its type or by the path to it.
    pub fn effectively_nullable(&self) -> bool {
        !self.graphql_type.is_non_null() || self.nullable_traversal_path
    }
    /// The same without the outer non-null.
    fn unwrap_non_null(self) -> Self {
        Self { graphql_type: self.graphql_type.nullable(), ..self }
    }
    /// The same for an item of the list. A default value is one for the whole list.
    fn into_item(self) -> Self {
        Self { graphql_type: self.graphql_type.item_type().clone(), has_default: false, ..self }
    }
}
impl From<&VariableUsageInfo> for TypeInfo {
    fn from(usage: &VariableUsageInfo) -> Self {
        Self { has_default: usage.has_default_value, ..Self::new(usage.expected_type.clone()) }
    }
}
impl fmt::Display for TypeInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.graphql_type.fmt(f)?;
        f.write_str(if self.nullable_traversal_path { " (through a nullable path)" } else { "" })?;
        f.write_str(if self.has_default { " (with a default value)" } else { "" })
    }
}

/// Whether a value of `variable` can be used at `location`. May be false for some cases where coercion
/// would succeed.
///
/// The types are compared layer by layer. A null is acceptable where the location is nullable, or if it has a default:
/// then the variable must be one that has no value where it could be null, like an argument that the client left out.
/// A single value is accepted where a list is expected. The named types at the bottom must be equal.
pub(super) fn are_types_compatible(mut location: TypeInfo, mut variable: TypeInfo) -> bool {
    loop {
        if location.has_default && variable.effectively_nullable() {
            // Without a value, the default is used.
            location = TypeInfo { has_default: false, ..location.unwrap_non_null() };
        } else if location.graphql_type.is_non_null() {
            if variable.effectively_nullable() {
                return false;
            }
            variable = variable.unwrap_non_null();
            location = location.unwrap_non_null();
        } else if location.graphql_type.is_list() {
            if variable.graphql_type.is_list() {
                // A nullable path can make the list null, but not its elements.
                variable = TypeInfo { nullable_traversal_path: false, ..variable.into_item() };
            } else {
                // A null becomes the whole list, and only another value becomes an item of it.
                variable = TypeInfo::new(variable.graphql_type.non_null());
            }
            location = location.into_item();
        } else {
            return location.graphql_type == variable.graphql_type.nullable();
        }
    }
}
