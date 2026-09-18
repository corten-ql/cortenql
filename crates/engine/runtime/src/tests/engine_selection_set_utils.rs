// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/EngineSelectionSetUtils.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;

// Kotlin line 9
pub fn create_engine_selection_set(type_: String, selections: String, variables: HashMap<String, Option<KotlinAny>>, schema: GraphQLSchema) -> EngineSelectionSet {
    return create_engine_selection_set(type_, selections, variables, EngineSchema::new(schema));
}

// Kotlin line 19
pub fn create_engine_selection_set(type_: String, selections: String, variables: HashMap<String, Option<KotlinAny>>, schema: EngineSchema) -> EngineSelectionSet {
    let factory = EngineSelectionSetFactoryImpl::new(schema);
    return factory.engine_selection_set(SelectionsParser::parse(type_, selections), variables);
}
