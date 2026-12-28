//! [`GlobalID`]: the ID of a node, which says what type the node has.
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use crate::api::reflect::{NodeObject, NodeOutput};

/// The ID of a node: its type and the ID within that type. `T` can also be an interface, in which
/// case [`type_name`](Self::type_name) tells the type of the object.
///
/// Fields and arguments of type `ID` that hold the ID of a node have this type in the generated code. Clients
/// see one opaque text for it, which the codec of the service makes from both parts. A resolver works with the
/// internal ID and never with that text. Two IDs are equal if both parts are.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// // The node resolver gets the ID and reads its internal part:
/// #[resolver]
/// async fn user_node(ctx: NodeContext<User>, database: &Database) -> NodeResult<User> {
///     let id = ctx.id().internal_id();
///     let user = database.users.lock().unwrap().get(id).cloned();
///     let (firstname, lastname) = user.ok_or_else(|| Throwable::message(format!("User not found: {id}")))?;
///     User::builder(&ctx).id(ctx.id().clone()).firstname(firstname).lastname(lastname).build()
/// }
///
/// // A field resolver refers to a node by an ID that it makes:
/// #[resolver]
/// async fn create_user(
///     ctx: FieldContext<mutation::CreateUser>,
///     database: &Database,
/// ) -> FieldResult<mutation::CreateUser> {
///     let input = ctx.arguments().input()?;
///     let id = database.add(&input.firstname()?, &input.lastname()?);
///     ctx.node_ref(&GlobalID::new(id))
/// }
/// # fn main() {}
/// ```
pub struct GlobalID<T> {
    type_name: String,
    internal_id: String,
    marker: PhantomData<fn() -> T>,
}
impl<T: NodeObject> GlobalID<T> {
    /// The ID of the node of the object type `T` with this internal ID.
    pub fn new(internal_id: impl Into<String>) -> Self {
        Self::of_type(T::NAME, internal_id)
    }
}
impl<T: NodeOutput> GlobalID<T> {
    /// An ID whose type name need not be that of `T`, as for an interface.
    pub(crate) fn of_type(type_name: impl Into<String>, internal_id: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), internal_id: internal_id.into(), marker: PhantomData }
    }
    /// The same ID as that of an interface of the type, or the other way around.
    pub fn cast<U: NodeOutput>(self) -> GlobalID<U> {
        GlobalID::of_type(self.type_name, self.internal_id)
    }
}
impl<T> GlobalID<T> {
    /// The name of the object type of the node.
    pub fn type_name(&self) -> &str {
        &self.type_name
    }
    /// The ID within the type, as the module that owns the type defines it, such as a database key.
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
