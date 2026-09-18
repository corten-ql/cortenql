// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/ObjectEngineResultTestHelper.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::coordinate::gj;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 24
pub struct ObjectEngineResultTestHelper {

}

impl ObjectEngineResultTestHelper {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn new_from_map(&self, type_: GraphQLObjectType, data: HashMap<String, Option<KotlinAny>>, errors: Vec<(String, KotlinError)>, current_path: Vec<String>, schema: EngineSchema, selection_set: EngineSelectionSet) -> ObjectEngineResultImpl { new_from_map(type_, data.rekey(type_, selection_set), errors.todo!("translate CallExpression at Kotlin line 57").to_mutable_list(), current_path, schema, selection_set) }

    pub fn new_from_map(&self, type_: GraphQLObjectType, data: HashMap<Key, Option<KotlinAny>>, errors: Vec<(Key, KotlinError)>, current_path: Vec<String>, schema: EngineSchema, selection_set: EngineSelectionSet) -> ObjectEngineResultImpl {
        let result = new_for_type(type_);
        result.field_resolution_state.complete(Unit);
        data.todo!("translate CallExpression at Kotlin line 76");
        return result;
    }

    fn convert_field_value(&self, key: Key, parent_type: GraphQLOutputType, field_type: GraphQLOutputType, value: Option<KotlinAny>, errors: Vec<(Key, KotlinError)>, current_path: Vec<String>, schema: EngineSchema, selection_set: EngineSelectionSet) -> Option<KotlinAny> {
        if value == None { return None };
        return todo!("translate WhenExpression at Kotlin line 130");
    }

    fn rekey(&self, type_: GraphQLObjectType, selection_set: EngineSelectionSet) -> HashMap<Key, Option<KotlinAny>> {
        if keys.todo!("translate CallExpression at Kotlin line 213") {
            todo!("translate AnnotatedExpression at Kotlin line 214");
        };
        let selections_by_name = selection_set.selections().todo!("translate CallExpression at Kotlin line 218");
        let map = HashMap::new();
        todo!("translate CallExpression at Kotlin line 221");
        return map.to_map();
    }
}
