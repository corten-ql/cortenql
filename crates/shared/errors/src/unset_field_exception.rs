// Ported from core/shared/errors/src/main/kotlin/viaduct/errors/UnsetFieldException.kt
use std::fmt;

use crate::throwable::ViaductException;

/// What this exception needs from graphql-java's `GraphQLObjectType`.
/// The GraphQL crate sits above this one, so it supplies the implementation.
pub trait ObjectTypeInfo {
    fn name(&self) -> &str;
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
    pub fn new(
        field_name: &str,
        object_type: &(impl ObjectTypeInfo + ?Sized),
        details: Option<&str>,
    ) -> Self {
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
impl ViaductException for UnsetFieldException {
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
