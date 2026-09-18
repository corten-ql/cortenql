// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/Viaduct.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 10
pub trait Viaduct {
    async fn execute(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> Standard;
    fn reactive_execute(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> Flow<ExecutionResult>;
    fn execute_async(&self, execution_input: ExecutionInput, schema_id: SchemaId, executor: Executor) -> CompletableFuture<Standard>;
    fn execute_async(&self, execution_input: ExecutionInput) -> CompletableFuture<Standard> { execute_async(execution_input, SchemaId::base, ForkJoinPool::common_pool()) }
    fn execute_async(&self, execution_input: ExecutionInput, schema_id: SchemaId) -> CompletableFuture<Standard> { execute_async(execution_input, schema_id, ForkJoinPool::common_pool()) }
    fn get_applied_scopes(&self, schema_id: SchemaId) -> Option<HashSet<String>>;
}
