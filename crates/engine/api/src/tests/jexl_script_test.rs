// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/testing/JEXLScriptTest.kt
use std::collections::{HashMap, HashSet};
use crate::checker_result::CheckerResult;
use crate::engine_object_data::EngineObjectData;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;

// Kotlin line 25
pub struct JEXLScriptTest {

}

impl JEXLScriptTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scripts_cannot_construct_objects_enable_pragmas_or_assign_global_bindings(&self) {
        todo!("translate ForExpression at Kotlin line 28");
    }

    pub fn shared_sandbox_denies_class_access_while_permitting_bound_operations(&self) { todo!("translate CallExpression at Kotlin line 35") }

    pub fn default_denials_do_not_share_mutable_exceptions_between_invocations(&self) { todo!("translate CallExpression at Kotlin line 63") }

    pub fn evaluates_ordinary_bindings_and_reports_the_script_coordinate_and_line(&self) { todo!("translate CallExpression at Kotlin line 75") }

    pub fn uncaught_throws_report_script_locations_and_capture_the_evaluation_stack(&self) { todo!("translate CallExpression at Kotlin line 88") }

    pub fn deferred_output_validation_and_conversion_preserve_original_failures_and_cancellation(&self) { todo!("translate CallExpression at Kotlin line 99") }

    pub fn throws_caught_by_scripts_do_not_cross_the_evaluation_boundary(&self) { todo!("translate CallExpression at Kotlin line 121") }

    pub fn providers_and_checkers_propagate_explicit_throws(&self) { todo!("translate CallExpression at Kotlin line 128") }

    pub fn rejects_the_rss_marker_in_copied_maps_arrays_and_nested_lists(&self) {
        todo!("translate ForExpression at Kotlin line 142");
        require_jexl_resolver_output(map_of(todo!("translate BinaryExpression at Kotlin line 148"), todo!("translate BinaryExpression at Kotlin line 148")), "Example/value".to_owned());
    }

    pub fn providers_and_checkers_operate_without_registry_definitions(&self) { todo!("translate CallExpression at Kotlin line 153") }

    pub fn ordinary_argument_maps_remain_read_only_and_unmarked(&self) { todo!("translate CallExpression at Kotlin line 164") }
}
