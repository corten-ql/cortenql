use std::sync::Arc;

use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use vd_engine_api::selections_parser::{from_data_fetching_environment, parse_selections};
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use vd_engine_api::JsonMap;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::parsed_selections::ParsedSelections;

use super::engine_selection_set_impl::{is_composite, EngineSelectionSetImpl};

pub struct EngineSelectionSetFactoryImpl {
    full_schema: EngineSchema,
}
impl EngineSelectionSetFactoryImpl {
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
        environment: &dyn ViaductDataFetchingEnvironment,
    ) -> Result<Option<Arc<dyn EngineSelectionSet>>, Throwable> {
        let type_name = environment.field_definition().ty.inner_named_type();
        if !self.full_schema.schema().types.get(type_name).is_some_and(is_composite) {
            return Ok(None);
        }
        let variables = (*environment.engine_execution_context().field_scope().variables).clone();
        self.from_parsed(from_data_fetching_environment(type_name, environment), variables).map(Some)
    }
}
