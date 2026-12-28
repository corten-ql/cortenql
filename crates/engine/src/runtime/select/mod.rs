//! Selection sets, as resolvers and the engine use them.
//!
//! A resolver sees what was selected below its field, or what a subquery or required selection
//! set selects, as an `EngineSelectionSet` (the trait is in `api`). This module has its
//! implementations:
//!
//! - [`EngineSelectionSetImpl`] is made from parsed text and variables. It flattens fragments
//!   into a list of fields with type conditions and applies `@skip` and `@include`.
//! - [`ProjectedEngineSelectionSet`] wraps one of those that was narrowed to an object type, and
//!   adds an index for lookups by result key and field name.
//!
//! [`create_selections`] makes the first kind from parsed selections, and [`create_selections_from_text`]
//! from text. The others come from narrowing (`selection_set_for_type`).
//!
//! [`project_owned_selections`] cuts selections down to the part that one resolver must produce
//! itself, and `extensions` has smaller helpers such as the conversion to a document.
mod create;
mod extensions;
mod field_selection_directives;
mod owned_selections;
mod projected_engine_selection_set;
mod selection_set;

pub use create::{create_selections, create_selections_from_text};
pub use extensions::*;
pub use owned_selections::project_owned_selections;
pub use projected_engine_selection_set::ProjectedEngineSelectionSet;
pub use selection_set::EngineSelectionSetImpl;
pub(crate) use selection_set::{is_composite, SelectionDirectives};
