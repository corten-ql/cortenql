// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/CheckerDispatcherImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::checker_executor::CheckerExecutor;

// Kotlin line 7
pub struct CheckerDispatcherImpl {
    checker_executor: CheckerExecutor,
    pub object_type_name: Option<String>,
    pub query_type_name: Option<String>,
    pub checker_type: Option<CheckerType>,
    pub required_selection_sets: Inferred,
    pub variable_definitions: HashMap<String, ResolverVariableDefinitions>,
    pub checker_metadata: Inferred,
    pub executor: Inferred,
}

impl CheckerDispatcherImpl {
    pub fn new(checker_executor: CheckerExecutor, object_type_name: Option<String>, query_type_name: Option<String>, checker_type: Option<CheckerType>) -> Self {
        Self { checker_executor, object_type_name, query_type_name, checker_type, required_selection_sets: checker_executor.required_selection_sets, variable_definitions: todo!("derive property at Kotlin line 17"), checker_metadata: checker_executor.checker_metadata, executor: checker_executor }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_factories: HashMap<String, EngineObjectDataFactory>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult {
        let object_data_map = object_data_factories.todo!("translate CallExpression at Kotlin line 34");
        return self.checker_executor.execute(arguments, object_data_map, context, checker_type);
    }
}
