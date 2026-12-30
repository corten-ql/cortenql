//! What the functions with `#[access_check]` get, and the fields that they can guard.
use std::ops::Deref;
use std::sync::Arc;

use cortenql_engine::api::JsonMap;
use cortenql_errors::error::Error;

use crate::api::context::Context;
use crate::api::input::Arguments;
use crate::api::object::Object;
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

/// What the access check of the field `F` gets: the arguments of the field.
///
/// It dereferences to [`Context`], so it also has `request_context`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// struct Admin;
///
/// #[access_check]
/// async fn only_admins(ctx: FieldCheckContext<mutation::CreateUser>) -> Result<()> {
///     ctx.request_context::<Admin>().map(|_| ()).ok_or_else(|| Error::message("Only for admins"))
/// }
/// # fn main() {}
/// ```
pub struct FieldCheckContext<F: OwnField> {
    context: Context,
    arguments: F::Arguments,
}
impl<F: OwnField> FieldCheckContext<F> {
    /// Called by the runtime.
    pub(crate) fn new(context: Context, arguments: Arc<JsonMap>) -> Result<Self, Error> {
        let arguments = F::Arguments::from_data(&context, arguments)?;
        Ok(Self { context, arguments })
    }
    /// The arguments of the field, as in a resolver. Each has a method that reads it, such as
    /// `ctx.arguments().name()?`.
    pub fn arguments(&self) -> &F::Arguments {
        &self.arguments
    }
}
impl<F: OwnField> Deref for FieldCheckContext<F> {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.context
    }
}
