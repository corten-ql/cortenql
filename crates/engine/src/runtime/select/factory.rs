//! The factory that the engine gives to resolvers to make selection sets.
//!
//! All of them are `EngineSelectionSetImpl`s on the full schema, whatever schema the client sees.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::ParsedSelections;

use super::selection_set::{is_composite, EngineSelectionSetImpl};
use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::selections_parser::{from_data_fetching_environment, parse_selections};
use crate::api::JsonMap;

/// Makes selection sets from text, from parsed selections and from the field that is being
/// resolved.
///
/// For a field the result is `None` if its type cannot have selections. Otherwise it has what is
/// selected below the field, with the variables of the operation.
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

    fn from_environment(
        &self,
        environment: &dyn CortenQLDataFetchingEnvironment,
    ) -> Result<Option<Arc<dyn EngineSelectionSet>>, Throwable> {
        let type_name = environment.field_definition().ty.inner_named_type();
        if !self.full_schema.schema().types.get(type_name).is_some_and(is_composite) {
            return Ok(None);
        }
        let variables = (*environment.engine_execution_context().field_scope().variables).clone();
        self.from_parsed(from_data_fetching_environment(type_name, environment), variables).map(Some)
    }
}
