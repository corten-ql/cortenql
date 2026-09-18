// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/ExecutionInputExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::execution_input::ExecutionInput;
use vd_service_api::execution_input::ExecutionInput;

// Kotlin line 6
pub fn to_engine_execution_input(receiver: ExecutionInput) -> EngineExecutionInput { EngineExecutionInput::new(operation_text, operation_name, operation_id, variables, execution_id, request_context) }
