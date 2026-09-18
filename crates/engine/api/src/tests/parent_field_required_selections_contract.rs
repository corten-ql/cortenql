// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ParentFieldRequiredSelectionsContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::feature_test_default;
use crate::tests::feature_test::fetch_as;

// Kotlin line 20
pub trait ParentFieldRequiredSelectionsContract {
    fn execute_direct_parent_selection(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 22");
        return execute_query(module, "{ company { user { parentCompanyName } } }".to_owned());
    }
    fn execute_nested_parent_selection(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 52");
        return execute_query(module, "{ organization { company { user { parentOrganizationName } } } }".to_owned());
    }
    fn resolver_selection_reads_parent_field(&self) {
        let result = execute_direct_parent_selection();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 95")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn resolver_selection_reads_nested_parent_field(&self) {
        let result = execute_nested_parent_selection();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 105")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn execution_resolves_parent_fields_for_each_object_in_list_child_fields(&self) {
        todo!("translate CallExpression at Kotlin line 113");
    }
    fn execution_resolves_interface_typed_parent_fields(&self) {
        todo!("translate CallExpression at Kotlin line 158");
    }
    fn execution_resolves_union_typed_parent_fields(&self) {
        todo!("translate CallExpression at Kotlin line 201");
    }
    fn execution_traverses_parent_after_normal_child_traversal_in_resolver_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 244");
    }
    fn execution_resolves_nested_object_selections_on_parent_fields(&self) {
        todo!("translate CallExpression at Kotlin line 297");
    }
    fn execution_resolves_repeated_aliased_parent_selections(&self) {
        todo!("translate CallExpression at Kotlin line 349");
    }
    fn each_child_field_can_read_its_own_parent_s_name(&self) {
        todo!("translate CallExpression at Kotlin line 393");
    }
    fn execution_propagates_checker_failures_from_real_fields_selected_under_parent(&self) {
        todo!("translate CallExpression at Kotlin line 435");
    }
    fn execution_skips_field_instrumentation_for_parent_field_itself(&self) {
        let nested_field_checker_count = AtomicInteger::new();
        let recording_instrumentation = RecordingInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 498");
        assert_eq!(1, nested_field_checker_count.get());
        let field_execution_coordinates = recording_instrumentation.field_execution_contexts.todo!("translate CallExpression at Kotlin line 550").to_set();
        let field_fetching_coordinates = recording_instrumentation.field_fetching_contexts.todo!("translate CallExpression at Kotlin line 556").to_set();
        assert_false(todo!("translate BinaryExpression at Kotlin line 562"));
        assert_false(todo!("translate BinaryExpression at Kotlin line 563"));
        assert!(todo!("translate BinaryExpression at Kotlin line 564"));
        assert!(todo!("translate BinaryExpression at Kotlin line 565"));
    }
}
