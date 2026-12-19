//! Selection sets, as resolvers and the engine use them.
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
