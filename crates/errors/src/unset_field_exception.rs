//! [`UnsetFieldException`]: tenant code read a field of an object that was not set.
//
// Ported from core/shared/errors/src/main/kotlin/viaduct/errors/UnsetFieldException.kt
use std::fmt;

use crate::throwable::CortenQLException;

/// What [`UnsetFieldException`] needs to know about an object type.
/// The GraphQL crate sits above this one, so it supplies the implementation.
pub trait ObjectTypeInfo {
    /// The name of the GraphQL type.
    fn name(&self) -> &str;
    /// Whether the type has a field with this name. If not, the name read was an alias.
    fn has_field(&self, field_name: &str) -> bool;
}

/// Raised when tenant code reads a field that was not set. A `TenantUsageException`
/// upstream, so it carries the same classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsetFieldException {
    /// The name of the GraphQL type that contains the unset field.
    pub type_name: String,
    message: String,
}

impl UnsetFieldException {
    /// Creates the error for reading `field_name` of `object_type`.
    ///
    /// The message names the field as `Type.field`, or as an aliased field if the type has no field with this
    /// name. `details`, if given, follow after a colon.
    pub fn new(field_name: &str, object_type: &(impl ObjectTypeInfo + ?Sized), details: Option<&str>) -> Self {
        let type_name = object_type.name().to_owned();
        let extra = details.map(|d| format!(": {d}")).unwrap_or_default();
        let message = if object_type.has_field(field_name) {
            format!("Attempted to access field {type_name}.{field_name} but it was not set{extra}")
        } else {
            format!("Attempted to access aliased field {field_name} but it was not set{extra}")
        };
        Self { type_name, message }
    }
}

impl fmt::Display for UnsetFieldException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for UnsetFieldException {}
impl CortenQLException for UnsetFieldException {
    fn is_tenant(&self) -> bool {
        true
    }
    fn is_tenant_usage(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Foo;
    impl ObjectTypeInfo for Foo {
        fn name(&self) -> &str {
            "Foo"
        }
        fn has_field(&self, field_name: &str) -> bool {
            field_name == "x"
        }
    }

    #[test]
    fn message_for_field_selection_and_details() {
        let m = |f, d| UnsetFieldException::new(f, &Foo, d).to_string();
        assert_eq!("Attempted to access field Foo.x but it was not set", m("x", None));
        assert_eq!("Attempted to access aliased field y but it was not set", m("y", None));
        assert_eq!("Attempted to access field Foo.x but it was not set: why", m("x", Some("why")));
    }
}
