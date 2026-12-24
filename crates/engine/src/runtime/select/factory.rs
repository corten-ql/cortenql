//! The factory that the engine gives to resolvers to make selection sets.
//!
//! All of them are `EngineSelectionSetImpl`s on the full schema, whatever schema the client sees.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::ParsedSelections;

use super::selection_set::EngineSelectionSetImpl;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;

/// Makes selection sets from text and from parsed selections.
pub struct EngineSelectionSetFactoryImpl {
    /// The schema with all scopes, which the selections are checked against.
    full_schema: EngineSchema,
}
impl EngineSelectionSetFactoryImpl {
    /// A factory for selections on this schema, which should be the full schema of the engine.
    pub fn new(full_schema: EngineSchema) -> Self {
        Self { full_schema }
    }
}

impl EngineSelectionSetFactory for EngineSelectionSetFactoryImpl {
    fn from_text(
        &self,
        type_name: &str,
        selections: &str,
        variables: JsonMap,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        self.from_parsed(parse_selections(type_name, selections)?, variables)
    }

    fn from_parsed(
        &self,
        selections: ParsedSelections,
        variables: JsonMap,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        Ok(Arc::new(EngineSelectionSetImpl::create(selections, variables, self.full_schema.clone())?))
    }
}
