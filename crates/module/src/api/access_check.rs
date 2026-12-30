//! The fields that a module can guard with an access check.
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
}
