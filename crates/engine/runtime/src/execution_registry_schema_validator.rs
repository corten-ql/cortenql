// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistrySchemaValidator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 9
pub fn log() -> Inferred { LoggerFactory::get_logger("viaduct.engine.runtime.tenantloading.ExecutionRegistrySchemaValidator".to_owned()) }

// Kotlin line 11
pub fn filter_fields_by_schema(fields: Vec<FieldEntryConfig>, schema: EngineSchema) -> Vec<FieldEntryConfig> { fields.todo!("translate CallExpression at Kotlin line 15") }

// Kotlin line 34
pub fn filter_nodes_by_schema(nodes: Vec<NodeEntryConfig>, schema: EngineSchema) -> Vec<NodeEntryConfig> { nodes.todo!("translate CallExpression at Kotlin line 38") }
