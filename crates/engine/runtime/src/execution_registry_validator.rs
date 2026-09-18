// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistryValidator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::tenant_module_exception::TenantModuleException;

// Kotlin line 8
pub fn validate_schema_free(registry: ExecutionRegistryConfigFile) {
    validate_fields(registry.fields);
    validate_nodes(registry.nodes);
}

// Kotlin line 13
pub fn validate_fields(fields: Vec<FieldEntryConfig>) -> Inferred { todo!("translate CallExpression at Kotlin line 15") }

// Kotlin line 20
pub fn validate_nodes(nodes: Vec<NodeEntryConfig>) -> Inferred { todo!("translate CallExpression at Kotlin line 21") }

// Kotlin line 26
fn check_duplicates<K, T>(items: Vec<T>, key: Box<dyn Fn(T) -> K>, message: Box<dyn Fn(T, T) -> String>) {
    let seen = HashMap::new();
    todo!("translate ForExpression at Kotlin line 32");
}
