// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/DocumentProviderFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 7
pub trait DocumentProviderFactory {
    fn create(&self, schema_id: SchemaId, schema: EngineSchema) -> PreparsedDocumentProvider;
}
