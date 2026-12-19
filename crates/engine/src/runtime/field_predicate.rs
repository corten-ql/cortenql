//! Questions about a field that planning asks, such as whether it has a resolver or a selective one.
//!
//! Only tests use this module; it is compiled with `cfg(test)`.
use std::sync::Arc;

use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// A yes or no question about a field of an object type. Cheap to clone.
#[derive(Clone)]
pub struct FieldPredicate(Predicate);

/// How a `FieldPredicate` answers.
#[derive(Clone)]
enum Predicate {
    /// The same answer for every field.
    Constant(bool),
    /// Asked with the type name and the field name.
    Function(Arc<dyn Fn(&str, &str) -> bool + Send + Sync>),
}

impl FieldPredicate {
    /// No for every field.
    #[cfg(test)]
    pub(crate) const NEVER: Self = Self(Predicate::Constant(false));
    /// Yes for every field.
    pub const ALWAYS: Self = Self(Predicate::Constant(true));

    /// The function gets the type name and the field name.
    pub fn new(predicate: impl Fn(&str, &str) -> bool + Send + Sync + 'static) -> Self {
        Self(Predicate::Function(Arc::new(predicate)))
    }
    /// Whether the field has a resolver.
    pub fn has_resolver(registry: Arc<DispatcherRegistry>) -> Self {
        Self::new(move |type_name, field_name| registry.field_resolver(type_name, field_name).is_some())
    }
    /// Whether the field has a resolver whose result depends on what is selected on the field.
    #[cfg(test)]
    pub(crate) fn is_resolver_selective(registry: Arc<DispatcherRegistry>) -> Self {
        Self::new(move |type_name, field_name| {
            registry.field_resolver(type_name, field_name).is_some_and(|resolver| resolver.is_selective())
        })
    }
    /// The answer for the field `field_name` of the object type `type_name`.
    pub fn test(&self, type_name: &str, field_name: &str) -> bool {
        match &self.0 {
            Predicate::Constant(value) => *value,
            Predicate::Function(predicate) => predicate(type_name, field_name),
        }
    }
    /// A predicate that holds if either does. Constants are simplified away.
    pub fn or(self, other: Self) -> Self {
        match (&self.0, &other.0) {
            (Predicate::Constant(true), _) | (_, Predicate::Constant(false)) => self,
            (Predicate::Constant(false), _) | (_, Predicate::Constant(true)) => other,
            _ => Self::new(move |type_name, field| self.test(type_name, field) || other.test(type_name, field)),
        }
    }
}
