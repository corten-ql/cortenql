// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/EngineDataExerciserTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;

// Kotlin line 13
pub struct EngineDataExerciserTest {
    fixture: Inferred,
}

impl EngineDataExerciserTest {
    pub fn new() -> Self {
        Self { fixture: Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 50")) }
    }

    pub fn empty_selections(&self) { todo!("translate CallExpression at Kotlin line 60") }

    pub fn non_traversable_selections_are_fetched(&self) { todo!("translate CallExpression at Kotlin line 72") }

    pub fn traversable_null_value_does_not_recurse(&self) { todo!("translate CallExpression at Kotlin line 82") }

    pub fn non_null_selections_throws_when_value_is_null(&self) {
        todo!("translate CallExpression at Kotlin line 94");
    }

    pub fn non_null_traversable_selections_throws_when_value_is_null(&self) {
        todo!("translate CallExpression at Kotlin line 109");
    }

    pub fn traversable_engine_object_data_value_recurses(&self) { todo!("translate CallExpression at Kotlin line 124") }

    pub fn traversable_list_iterates_and_recurses(&self) { todo!("translate CallExpression at Kotlin line 138") }

    pub fn traversable_empty_list(&self) { todo!("translate CallExpression at Kotlin line 154") }

    pub fn traversable_list_with_nulls_skips_nulls(&self) { todo!("translate CallExpression at Kotlin line 166") }

    pub fn traversable_unexpected_value_throws(&self) {
        todo!("translate CallExpression at Kotlin line 180");
    }

    pub fn traversable_abstract_mergeable_selections(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent();
        todo!("translate CallExpression at Kotlin line 200");
    }

    pub fn mixed_traversable_and_non_traversable(&self) { todo!("translate CallExpression at Kotlin line 238") }

    pub fn multi_level_nesting(&self) { todo!("translate CallExpression at Kotlin line 250") }
}

pub struct EngineDataExerciserTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub factory: Inferred,
}

impl EngineDataExerciserTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: sdl.as_viaduct_schema, factory: EngineSelectionSetFactoryImpl::new(self.schema) }
    }

    pub fn mk_engine_object_data(&self, type_name: String, selections: (String, Option<KotlinAny>)) -> Inferred { ResolvedEngineObjectData::new(todo!("translate PostfixExpression at Kotlin line 21"), map_of(selections)) }

    pub fn mk_selection_set(&self, type_name: String, selections: String) -> Inferred { self.factory.engine_selection_set(type_name, selections, HashMap::new()) }

    pub fn mk_tracking_object_data(&self, underlying: EngineObjectData) -> Inferred { RecordingEngineObjectData::new(underlying) }
}

pub struct EngineDataExerciserTest_Fixture_RecordingEngineObjectData {
    underlying: EngineObjectData,
    pub fetched: Inferred,
    pub type_: Inferred,
}

impl EngineDataExerciserTest_Fixture_RecordingEngineObjectData {
    pub fn new(underlying: EngineObjectData) -> Self {
        Self { underlying, fetched: HashSet::new(), type_: todo!("derive property at Kotlin line 30") }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> {
        self.fetched += selection;
        return self.underlying.fetch(selection);
    }

    pub async fn fetch_or_null(&self, selection: String) -> Inferred { self.underlying.fetch_or_null(selection) }

    pub async fn fetch_selections(&self) -> Inferred { self.underlying.fetch_selections() }
}
