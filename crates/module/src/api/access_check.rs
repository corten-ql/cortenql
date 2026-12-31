//! What the functions with `#[access_check]` get, and the fields and types that they can guard.
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;

use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::{Error, InvalidArgumentError};

use crate::api::context::Context;
use crate::api::input::Arguments;
use crate::api::object::{to_object, EngineObjectRef, Object};
use crate::api::reflect::OutputField;

/// A field of an object type that is in the schema files of this module.
#[diagnostic::on_unimplemented(
    message = "this module cannot have an access check for the field `{Self}`",
    note = "it has to be a field of an object type, in the schema files of this module. The app can guard any field \
            with `AccessChecks`"
)]
pub trait OwnField: OutputField<Parent: Object> {
    /// The arguments of the field, or `NoArguments` if it has none.
    type Arguments: Arguments;
    /// Whether the field is a mutation. Its object has no fields that a check could read.
    const IS_MUTATION: bool;
}

/// An object type that is in the schema files of this module, and is no root type.
#[diagnostic::on_unimplemented(
    message = "this module cannot have an access check for the type `{Self}`",
    note = "it has to be an object type in the schema files of this module. For the query type, the mutation type and \
            types that group mutations, check their fields"
)]
pub trait OwnType: Object {}

/// What the access check of the field `F` gets: the arguments of the field, and the object that has it.
///
/// It dereferences to [`Context`], so it also has `request_context`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// struct Viewer {
///     id: String,
/// }
///
/// #[access_check(object = "id")]
/// async fn only_oneself(ctx: FieldCheckContext<user::Lastname>) -> Result<()> {
///     let id = ctx.object_value()?.try_id()?;
///     match ctx.request_context::<Viewer>() {
///         Some(viewer) if viewer.id == id.internal_id() => Ok(()),
///         _ => Err(Error::message("Only for the user")),
///     }
/// }
/// # fn main() {}
/// ```
pub struct FieldCheckContext<F: OwnField> {
    object: CheckedObject,
    arguments: F::Arguments,
}
impl<F: OwnField> FieldCheckContext<F> {
    /// Called by the runtime.
    pub(crate) fn new(object: CheckedObject, arguments: Arc<JsonMap>) -> Result<Self, Error> {
        let arguments = F::Arguments::from_data(&object.context, arguments)?;
        Ok(Self { object, arguments })
    }
    /// The arguments of the field, as in a resolver. Each has a method that reads it, such as
    /// `ctx.arguments().name()?`.
    pub fn arguments(&self) -> &F::Arguments {
        &self.arguments
    }
    /// The object that has the field, with the fields that the check requires with `object = "..."`. They are there
    /// already, so there is nothing to wait for. Fails if the check requires none.
    pub fn object_value(&self) -> Result<F::Parent, Error> {
        self.object.value()
    }
}
impl<F: OwnField> Deref for FieldCheckContext<F> {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.object.context
    }
}

/// What the access check of the type `T` gets: the object that somebody wants to read.
///
/// It dereferences to [`Context`], so it also has `request_context`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// struct Viewer {
///     id: String,
/// }
///
/// #[access_check(object = "id")]
/// async fn only_oneself(ctx: TypeCheckContext<User>) -> Result<()> {
///     let id = ctx.object_value()?.try_id()?;
///     match ctx.request_context::<Viewer>() {
///         Some(viewer) if viewer.id == id.internal_id() => Ok(()),
///         _ => Err(Error::message("Only for the user")),
///     }
/// }
/// # fn main() {}
/// ```
pub struct TypeCheckContext<T: OwnType> {
    object: CheckedObject,
    object_type: PhantomData<fn() -> T>,
}
impl<T: OwnType> TypeCheckContext<T> {
    /// Called by the runtime.
    pub(crate) fn new(object: CheckedObject) -> Self {
        Self { object, object_type: PhantomData }
    }
    /// The object, with the fields that the check requires with `object = "..."`. They are there already, so there is
    /// nothing to wait for. Fails if the check requires none.
    pub fn object_value(&self) -> Result<T, Error> {
        self.object.value()
    }
}
impl<T: OwnType> Deref for TypeCheckContext<T> {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.object.context
    }
}

/// The object that a check looks at.
pub(crate) struct CheckedObject {
    pub context: Context,
    /// `None` if the check requires no fields of it.
    pub required: Option<Arc<dyn SyncEngineObjectData>>,
}
impl CheckedObject {
    fn value<T: Object>(&self) -> Result<T, Error> {
        let Some(required) = &self.required else {
            let message = "This access check requires no fields. Name those that it reads, as in \
                           `#[access_check(object = \"id\")]`";
            return Err(InvalidArgumentError(message.into()).into());
        };
        to_object(&self.context, EngineObjectRef::Data(required.clone()))
    }
}

/// Used by `#[access_check(object = "...")]`, to refuse it on a mutation.
#[doc(hidden)]
pub const fn can_require_fields<F: OwnField>() {
    assert!(
        !F::IS_MUTATION,
        "the access check of a mutation cannot require fields, because its object has none that a check could read"
    );
}
