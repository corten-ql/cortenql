use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use crate::reflect::{NodeObject, NodeOutput};

/// The ID of a node: its type and the ID within that type. `T` can also be an interface, in which
/// case [`type_name`](Self::type_name) tells the type of the object.
pub struct GlobalID<T> {
    type_name: String,
    internal_id: String,
    marker: PhantomData<fn() -> T>,
}
impl<T: NodeObject> GlobalID<T> {
    pub fn new(internal_id: impl Into<String>) -> Self {
        Self::of_type(T::NAME, internal_id)
    }
}
impl<T: NodeOutput> GlobalID<T> {
    pub(crate) fn of_type(type_name: impl Into<String>, internal_id: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), internal_id: internal_id.into(), marker: PhantomData }
    }
    /// The same ID as that of an interface of the type, or the other way around.
    pub fn cast<U: NodeOutput>(self) -> GlobalID<U> {
        GlobalID::of_type(self.type_name, self.internal_id)
    }
}
impl<T> GlobalID<T> {
    pub fn type_name(&self) -> &str {
        &self.type_name
    }
    pub fn internal_id(&self) -> &str {
        &self.internal_id
    }
}

// Derived implementations would ask the same of `T`.
impl<T> Clone for GlobalID<T> {
    fn clone(&self) -> Self {
        Self { type_name: self.type_name.clone(), internal_id: self.internal_id.clone(), marker: PhantomData }
    }
}
impl<T> PartialEq for GlobalID<T> {
    fn eq(&self, other: &Self) -> bool {
        (&self.type_name, &self.internal_id) == (&other.type_name, &other.internal_id)
    }
}
impl<T> Eq for GlobalID<T> {}
impl<T> Hash for GlobalID<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (&self.type_name, &self.internal_id).hash(state);
    }
}
impl<T> fmt::Debug for GlobalID<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GlobalID({}:{})", self.type_name, self.internal_id)
    }
}
