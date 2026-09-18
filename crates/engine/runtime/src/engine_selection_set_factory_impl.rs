// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/EngineSelectionSetFactoryImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 12
pub struct EngineSelectionSetFactoryImpl {
    full_schema: EngineSchema,
}

impl EngineSelectionSetFactoryImpl {
    pub fn new(full_schema: EngineSchema) -> Self {
        Self { full_schema }
    }

    pub fn engine_selection_set(&self, type_name: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl { EngineSelectionSetImpl::create(SelectionsParser::parse(type_name, selections), variables, self.full_schema) }

    pub fn engine_selection_set(&self, selections: ParsedSelections, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { EngineSelectionSetImpl::create(selections, variables, self.full_schema) }

    pub fn engine_selection_set(&self, env: DataFetchingEnvironment) -> Option<EngineSelectionSetImpl> { env.execution_step_info.type_.todo!("translate CallExpression at Kotlin line 42") }
}
