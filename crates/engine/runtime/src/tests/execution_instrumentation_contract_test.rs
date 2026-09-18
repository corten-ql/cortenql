// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecutionInstrumentationContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use crate::scope_instrumentation::ScopeInstrumentation;

// Kotlin line 6
pub struct ExecutionInstrumentationContractTest {
    pub execution_instrumentation: Inferred,
    pub mixed_introspection_error: String,
}

impl ExecutionInstrumentationContractTest {
    pub fn new() -> Self {
        Self { execution_instrumentation: ScopeInstrumentation::new()::as_standard_instrumentation, mixed_introspection_error: "Introspective queries cannot select non-introspective fields.".to_owned() }
    }
}
