//! Selection sets, as resolvers and the engine use them.
mod covers;
mod engine_selection_set_extensions_oss;
mod engine_selection_set_factory_impl;
mod engine_selection_set_impl;
mod field_selection_directives;
mod projected_engine_selection_set;

pub use covers::covers;
pub use engine_selection_set_extensions_oss::*;
pub use engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
pub(crate) use engine_selection_set_impl::is_composite;
pub use engine_selection_set_impl::EngineSelectionSetImpl;
pub use projected_engine_selection_set::ProjectedEngineSelectionSet;
