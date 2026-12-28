//! The traits for GraphQL objects that pass between the engine and module APIs.
//!
//! [`EngineObjectData`] is an object whose fields may still be resolving, [`SyncEngineObjectData`] one
//! that is resolved, and [`NodeReference`] and [`RootFieldReference`] stand for objects that the engine
//! resolves later. `resolved_engine_object_data` has the implementation for known values.
use std::any::Any;

use apollo_compiler::schema::ObjectType;
use apollo_compiler::Node;
use cortenql_errors::throwable::{Kind, Throwable};
use futures_util::future::{BoxFuture, FutureExt};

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
/// Module code looks up fields by selection: the alias, or the field name if there is none. Objects passed to
/// resolvers can have aliases. A resolver can return such an object, so the engine reads the objects that resolvers
/// return by field, with [`fetch_field`](Self::fetch_field).
///
/// Objects can be partial, so even non-nullable fields may be unset. Reading one with
/// [`fetch`](Self::fetch) fails, which finds mistakes in application code early. The engine itself
/// mostly uses [`fetch_or_null`](Self::fetch_or_null), since a schema may change under it.
///
/// Nothing here checks values against the schema. The engine guarantees that for objects it passes
/// in, and a module API must guarantee it for objects it returns.
pub trait EngineObjectData: EngineObject {
    /// Fails with an `UnsetFieldException` if the selection is unset.
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>>;
    /// Like [`fetch`](Self::fetch), but gives null for an unset selection.
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>>;
    /// The selections that this object has.
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>>;
    /// The value of a field of the schema with these arguments, whatever its alias is. If the object has several, that
    /// of the selection `key`. `None` if the object does not have it. Fails if the object knows that the field was left
    /// out by mistake.
    fn fetch_field<'a>(
        &'a self,
        field_name: &'a str,
        arguments: &'a JsonMap,
        key: &'a str,
    ) -> BoxFuture<'a, Result<Option<EngineValue>, Throwable>> {
        async move {
            if let Some(sync) = self.as_sync() {
                return sync.get_field(field_name, arguments, key);
            }
            let value = self.fetch_or_null(field_name).await?;
            if !value.is_null() {
                return Ok(Some(value));
            }
            match self.fetch_selections().await {
                Ok(selections) => Ok(selections.iter().any(|selection| selection == field_name).then_some(value)),
                Err(failure) if failure.kind() == Kind::Cancelled => Err(failure),
                // Nobody can say whether the field is missing.
                Err(_) => Ok(Some(value)),
            }
        }
        .boxed()
    }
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
    /// Whether a selection of this object has the value of the field with these arguments.
    fn is_selection_of(&self, selection: &str, field_name: &str, _arguments: &JsonMap) -> bool {
        selection == field_name
    }
    /// Whether a client chose the name of the selection, and it is another field than the one with this name.
    fn is_other_field(&self, _selection: &str, _field_name: &str) -> bool {
        false
    }
    /// See [`fetch_field`](EngineObjectData::fetch_field). An object without aliases has one value for a field, which
    /// is for all arguments.
    fn get_field(&self, field_name: &str, _arguments: &JsonMap, _key: &str) -> Result<Option<EngineValue>, Throwable> {
        let value = self.get_or_null(field_name)?;
        Ok((!value.is_null() || self.is_present(field_name)).then_some(value))
    }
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
