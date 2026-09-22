//! Whether the value of a variable can be used at some place. Kotlin: `Utils.kt`.
use std::fmt;

use apollo_compiler::ast::Type;
use vd_shared_graphql::variable_usage_info_visitor::VariableUsageInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TypeInfo {
    pub ty: Type,
    /// Whether the value is reached through a path that may contain null.
    pub nullable_traversal_path: bool,
    /// Whether a default argument or input field value can take the place of the value.
    pub has_default: bool,
}
impl TypeInfo {
    pub fn new(ty: Type) -> Self {
        Self { ty, nullable_traversal_path: false, has_default: false }
    }
    pub fn effectively_nullable(&self) -> bool {
        !self.ty.is_non_null() || self.nullable_traversal_path
    }
    fn unwrap_non_null(self) -> Self {
        Self { ty: self.ty.nullable(), ..self }
    }
    fn into_item(self) -> Self {
        Self { ty: self.ty.item_type().clone(), ..self }
    }
}
impl From<&VariableUsageInfo> for TypeInfo {
    fn from(usage: &VariableUsageInfo) -> Self {
        Self { has_default: usage.has_default_value, ..Self::new(usage.ty.clone()) }
    }
}
impl fmt::Display for TypeInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.ty.fmt(f)?;
        f.write_str(if self.nullable_traversal_path { " (through a nullable path)" } else { "" })?;
        f.write_str(if self.has_default { " (with a default value)" } else { "" })
    }
}

/// Whether `variable` can be coerced to `location`. May be false for some cases where coercion
/// would succeed.
pub(super) fn are_types_compatible(mut location: TypeInfo, mut variable: TypeInfo) -> bool {
    loop {
        if location.has_default && variable.effectively_nullable() {
            // The default value is used instead of null.
            location = TypeInfo { has_default: false, ..location.unwrap_non_null() };
        } else if location.ty.is_non_null() {
            let fits_element = location.ty.is_list() && !variable.ty.is_list();
            if !fits_element {
                if variable.effectively_nullable() {
                    return false;
                }
                variable = variable.unwrap_non_null();
            }
            location = location.unwrap_non_null();
        } else if location.ty.is_list() {
            if variable.ty.is_list() {
                // A nullable path can make the list null, but not its elements.
                variable = TypeInfo { nullable_traversal_path: false, ..variable.into_item() };
            }
            location = location.into_item();
        } else {
            return location.ty == variable.ty.nullable();
        }
    }
}
