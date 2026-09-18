// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistryBootstrapperCycleTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::MockCheckerExecutorFactory;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;

// Kotlin line 17
pub struct ExecutionRegistryBootstrapperCycleTest {
    schema: Inferred,
    module: Inferred,
}

impl ExecutionRegistryBootstrapperCycleTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent()), module: EngineTestModule::new(self.schema, vec![todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 58")]) }
    }

    fn field_executor_with_object_selections(&self, type_name: String, field_name: String, selections: String) -> FieldResolverExecutor {
        let rss = RequiredSelectionSet::new(SelectionsParser::parse(type_name, format!("fragment _ on {} { {} }", type_name, selections)), vec![], false);
        return todo!("translate ObjectLiteralExpression at Kotlin line 38");
    }

    pub fn cycle_detection_fires_through_file_based_bootstrapping(&self) {
        todo!("translate CallExpression at Kotlin line 64");
    }
}
