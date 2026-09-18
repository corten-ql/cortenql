// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/FieldCompleterBypassPolicyCheckTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;

// Kotlin line 25
pub struct FieldCompleterBypassPolicyCheckTest {
    sdl: String,
}

impl FieldCompleterBypassPolicyCheckTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 35").trim_indent() }
    }

    fn failing_checker(&self) -> CheckerDispatcher {
        let check_error = IllegalAccessException::new("permission denied".to_owned());
        return todo!("translate ObjectLiteralExpression at Kotlin line 47").todo!("translate CallExpression at Kotlin line 65");
    }

    async fn execute(&self, query: String, airbnb_bypass_policy_check_during_completion: bool, coordinate: Coordinate, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, required_selection_set_registry: RequiredSelectionSetRegistry) -> Inferred { execute_viaduct_modern_graph_ql(self.sdl, resolvers, query, map_of(todo!("translate BinaryExpression at Kotlin line 90")), airbnb_bypass_policy_check_during_completion, required_selection_set_registry) }

    pub fn flag_on_and_internal_rss_directive_bypasses_the_checker(&self) {
        todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn flag_on_but_no_directive_enforces_the_checker(&self) {
        todo!("translate CallExpression at Kotlin line 120");
    }

    pub fn flag_off_ignores_the_directive_and_enforces_the_checker(&self) {
        todo!("translate CallExpression at Kotlin line 135");
    }
}
