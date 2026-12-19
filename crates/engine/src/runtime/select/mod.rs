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
//! - [`ExecutionSelectionSet`] is a view of the selections of a query plan during execution. It
//!   keeps what the plan knows, so nothing is parsed or planned again.
//!
//! [`EngineSelectionSetFactoryImpl`] creates the first kind from text, parsed selections or the
//! field that is being resolved. The others come from narrowing (`selection_set_for_type`) and
//! from execution.
//!
//! Operations on any of them: `covers` tells whether one selection set has all fields of
//! another, which selective resolvers use to decide whether a result is enough;
//! [`project_owned_selections`] cuts selections down to the part that one resolver must produce
//! itself; `extensions` has smaller helpers such as hashing and conversion to a document.
mod covers;
mod execution_selection_set;
mod extensions;
mod factory;
mod field_selection_directives;
mod owned_selections;
mod projected_engine_selection_set;
mod selection_set;

pub use covers::covers;
pub use execution_selection_set::ExecutionSelectionSet;
pub use extensions::*;
pub use factory::EngineSelectionSetFactoryImpl;
pub use owned_selections::project_owned_selections;
pub use projected_engine_selection_set::ProjectedEngineSelectionSet;
pub(crate) use selection_set::is_composite;
pub use selection_set::EngineSelectionSetImpl;
