// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/EngineDataExerciser.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::coordinate::gj;
use vd_engine_runtime::engine_selection_set_extensions_oss::coord;

// Kotlin line 12
pub struct EngineDataExerciser {

}

impl EngineDataExerciser {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn exercise(&self, engine_object_data: EngineObjectData, ctx: EngineExecutionContext, required_selection_set: RequiredSelectionSet) {
        exercise(engine_object_data, ctx.full_schema, ctx.engine_selection_set_factory.engine_selection_set(required_selection_set.selections, HashMap::new()));
    }

    pub async fn exercise(&self, engine_object_data: EngineObjectData, schema: EngineSchema, ss: EngineSelectionSet) {
        let projected = ss.selection_set_for_type(engine_object_data.type_.name);
        let fetched_selections = engine_object_data.fetch_selections().to_set();
        let traversable_selections = projected.traversable_selections().todo!("translate CallExpression at Kotlin line 49").to_set();
        projected.selections().todo!("translate CallExpression at Kotlin line 52");
    }

    pub async fn traverse_and_exercise(&self, value: Option<KotlinAny>, schema: EngineSchema, sub_selections: EngineSelectionSet) { todo!("translate WhenExpression at Kotlin line 80") }
}
