// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/NodeDataLoaderContract.kt
use std::collections::{HashMap, HashSet};
use crate::caller::Caller;
use crate::engine_object_data::EngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 14
pub trait NodeDataLoaderContract {
    fn batch_node_resolution_clears_field_scope_to_prevent_cross_field_contamination(&self) {
        let mut fragments_in_batch_resolver: Option<HashMap<String, KotlinAny>> = None;
        let mut variables_in_batch_resolver: Option<HashMap<String, KotlinAny>> = None;
        let node_schema = todo!("translate StringTemplateExpression at Kotlin line 21").trim_indent();
        todo!("translate CallExpression at Kotlin line 31").todo!("translate CallExpression at Kotlin line 64");
    }
    fn node_resolver_is_the_caller_for_fields_selected_under_the_node(&self) {
        let mut captured_caller: Option<Caller> = None;
        let node_schema = todo!("translate StringTemplateExpression at Kotlin line 110").trim_indent();
        todo!("translate CallExpression at Kotlin line 117").todo!("translate CallExpression at Kotlin line 138");
    }
    fn node_resolver_is_the_caller_for_a_nested_rss_backed_resolver_under_the_node(&self) {
        let mut captured_caller: Option<Caller> = None;
        let node_schema = todo!("translate StringTemplateExpression at Kotlin line 150").trim_indent();
        todo!("translate CallExpression at Kotlin line 161").todo!("translate CallExpression at Kotlin line 192");
    }
}
