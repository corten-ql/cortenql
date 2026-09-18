// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/AccessCheckExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::parent_supplied_value::ParentSuppliedValue;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use crate::field_resolution_result::FieldResolutionResult;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::mat::Mat;
use crate::mat_result::MatResult;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 33
pub struct AccessCheckExecutionContractTest {

}

impl AccessCheckExecutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn late_child_plan_resolves_an_uncovered_mat_object_after_root_completion(&self) {
        let original = mk_execution_parameters("extend type Query { marker: Int, status: Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 40"), "{ marker status }".to_owned());
        let type_ = original.engine_execution_context.active_schema.schema.query_type;
        ExecutionTestHelpers::todo!("translate CallExpression at Kotlin line 42");
    }

    pub fn parent_denial_does_not_strand_a_late_checker_read_of_a_selective_object(&self, input_source: CheckerInputSource) {
        let checker_read = AtomicReference::new();
        let parent_release = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 88").todo!("translate CallExpression at Kotlin line 138");
    }

    fn supplied_details(&self, type_: GraphQLObjectType, status: i32) -> ParentSuppliedValue { todo!("translate CallExpression at Kotlin line 158") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessCheckExecutionContractTest_CheckerInputSource {
    REQUIRED_SELECTION,
    SUBQUERY
}
