//! The traits for GraphQL objects that pass between the engine and tenant APIs.
//!
//! [`EngineObjectData`] is an object whose fields may still be resolving, [`SyncEngineObjectData`] one
//! that is resolved, and [`NodeReference`] and [`RootFieldReference`] stand for objects that the engine
//! resolves later. `resolved_engine_object_data` has the implementation for known values.
use std::any::Any;

use apollo_compiler::schema::ObjectType;
use apollo_compiler::Node;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;

/// An object type of a schema. Cheap to clone.
pub type GraphQLObjectType = Node<ObjectType>;

/// Something that stands for a GraphQL object. The supertrait `Any` allows downcasts.
pub trait EngineObject: Any + Send + Sync {
    /// The concrete type of the object.
    fn object_type(&self) -> &GraphQLObjectType;
}

/// A resolved GraphQL object, whose fields may still be resolving in the background.
///
/// Fields are looked up by selection: the alias, or the field name if there is none. Objects passed
/// to resolvers can have aliases. Objects returned by resolvers must use field names.
///
/// Objects can be partial, so even non-nullable fields may be unset. Reading one with
/// [`fetch`](Self::fetch) fails, which finds mistakes in application code early. The engine itself
/// mostly uses [`fetch_or_null`](Self::fetch_or_null), since a schema may change under it.
///
/// Nothing here checks values against the schema. The engine guarantees that for objects it passes
/// in, and a tenant API must guarantee it for objects it returns.
pub trait EngineObjectData: EngineObject {
    /// Fails with an `UnsetFieldException` if the selection is unset.
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>>;
    /// Like [`fetch`](Self::fetch), but gives null for an unset selection.
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>>;
    /// The selections that this object has.
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>>;
    /// This object if it can be read without waiting. Every [`SyncEngineObjectData`] must return itself.
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        None
    }
}

/// An object that is already resolved. Kotlin: `EngineObjectData.Sync`.
pub trait SyncEngineObjectData: EngineObjectData {
    /// Fails with an `UnsetFieldException` if the selection is unset.
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable>;
    /// Like [`get`](Self::get), but gives null for an unset selection.
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable>;
    /// Whether the selection is set, without reading its value. A set selection can still be null
    /// or fail with a field error.
    fn is_present(&self, selection: &str) -> bool;
    /// The selections that this object has.
    fn get_selections(&self) -> Result<Vec<String>, Throwable>;
}

/// The data behind a reference to a node.
pub trait NodeEngineObjectData: EngineObjectData {
    /// The serialized global ID.
    fn id(&self) -> &str;
}

/// A reference to a node. It gives access to the ID, but not to the fields.
pub trait NodeReference: EngineObject {
    /// The serialized global ID.
    fn id(&self) -> &str;
}

/// A reference to a root field that is not resolved yet.
pub trait RootFieldReference: EngineObject {
    /// From the root type to the field, such as `["_factories", "translatedText", "create"]`.
    fn root_field_path(&self) -> &[String];
    /// The arguments of the root field.
    fn args(&self) -> &JsonMap;
}
