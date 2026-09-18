// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/spi/FieldResolverExecutorTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_object_data::EngineObjectData;
use crate::engine_selection_set::EngineSelectionSet;

// Kotlin line 11
pub struct FieldResolverExecutorTest {

}

impl FieldResolverExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn selector_hash_code_excludes_selections(&self) {
        let selections = mockk();
        let arguments = map_of(todo!("translate BinaryExpression at Kotlin line 15"));
        let sync_object_value_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 16");
        let selector = selector(arguments, selections, sync_object_value_getter);
        assert_eq!(31 * System::identity_hash_code(sync_object_value_getter) + arguments.hash_code(), selector.hash_code());
        todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn selectors_with_different_selections_remain_distinct_despite_hash_collision(&self) {
        let sync_object_value_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 28");
        let first = selector(HashMap::new(), mockk(), sync_object_value_getter);
        let second = selector(HashMap::new(), mockk(), sync_object_value_getter);
        assert_not_equals(first, second);
        assert_eq!(first.hash_code(), second.hash_code());
        assert_eq!(2, map_of(todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 34")).len());
    }

    fn selector(&self, arguments: HashMap<String, Option<KotlinAny>>, selections: Option<EngineSelectionSet>, sync_object_value_getter: Box<dyn Fn() -> Sync>) -> Inferred { FieldResolverExecutor::Selector::new(arguments, selections, sync_object_value_getter, todo!("translate LambdaExpression at Kotlin line 45")) }
}
