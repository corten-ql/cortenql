// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::viaduct_resolver_instrumentation::SyncFetchFunction;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;

// Kotlin line 7
pub struct InstrumentedEngineObjectData {

}

impl InstrumentedEngineObjectData {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct InstrumentedEngineObjectData_Sync {
    pub engine_object_data: Sync,
    pub resolver_instrumentation: ViaductResolverInstrumentation,
    pub instrumentation_state: InstrumentationState,
    pub type_: Inferred,
}

impl InstrumentedEngineObjectData_Sync {
    pub fn new(engine_object_data: Sync, resolver_instrumentation: ViaductResolverInstrumentation, instrumentation_state: InstrumentationState) -> Self {
        Self { engine_object_data, resolver_instrumentation, instrumentation_state, type_: todo!("derive property at Kotlin line 32") }
    }

    pub fn get(&self, selection: String) -> Option<KotlinAny> { todo!("translate CallExpression at Kotlin line 34") }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> { todo!("translate CallExpression at Kotlin line 36") }

    pub fn is_present(&self, selection: String) -> bool { self.engine_object_data.is_present(selection) }

    pub fn get_selections(&self) -> Vec<String> { self.engine_object_data.get_selections() }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { get_or_null(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> { get_selections() }

    fn instrumented_get(&self, selection: String, get_block: Box<dyn Fn() -> Option<KotlinAny>>) -> Option<KotlinAny> {
        let params = ViaductResolverInstrumentation::InstrumentFetchSelectionParameters::new(selection, self.engine_object_data.type_.name);
        let value = self.resolver_instrumentation.instrument_read_selection(todo!("translate CallExpression at Kotlin line 57"), params, self.instrumentation_state).fetch();
        return wrap_nested_sync_engine_object_data(value);
    }

    fn wrap_nested_sync_engine_object_data(&self, value: Option<KotlinAny>) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 65") }
}

// Kotlin line 74
fn copy_on_wrap_list(list: Vec<KotlinAny>, wrap: Box<dyn Fn(Option<KotlinAny>) -> Option<KotlinAny>>) -> Vec<KotlinAny> {
    let mut result: Option<ArrayList<Option<KotlinAny>>> = None;
    todo!("translate ForExpression at Kotlin line 88");
    return result.unwrap_or_else(|| list);
}
