//! How the fields below a value are resolved: by their resolvers, or by reading the parent's value.
/// How the fields below an object are resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ResolutionPolicy {
    /// Runs the registered resolvers. A field without one is read from its parent object.
    #[default]
    Standard,
    /// The parent took responsibility for its fields, usually by returning a
    /// [`ParentManagedValue`](crate::api::engine_value::ParentManagedValue). Registered resolvers are
    /// ignored and every field is read from its parent object.
    ParentManaged,
}
