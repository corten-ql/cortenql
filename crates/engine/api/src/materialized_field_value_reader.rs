// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/MaterializedFieldValueReader.kt
use std::collections::{HashMap, HashSet};
use crate::engine_object_data::EngineObjectData;
use crate::resolution_policy::ResolutionPolicy;

// Kotlin line 7
pub trait MaterializedFieldValueReader {
    fn supports_materialization(&self, source: EngineObjectData) -> bool { true }
    async fn read(&self, source: EngineObjectData, field_name: String, response_key: String) -> ReadResult;
    fn read_if_ready(&self, source: EngineObjectData, field_name: String, response_key: String) -> Option<ReadResult> { None }
    async fn read_for_coverage(&self, source: EngineObjectData, field_name: String, response_key: String) -> Option<ReadResult> { read(source, field_name, response_key) }
    fn resolution_policy(&self, source: EngineObjectData, inherited: ResolutionPolicy) -> ResolutionPolicy { inherited }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedFieldValueReader_ReadResult {
    pub value: Option<KotlinAny>,
    pub field_is_missing: bool,
}

impl MaterializedFieldValueReader_ReadResult {
    pub fn new(value: Option<KotlinAny>, field_is_missing: bool) -> Self {
        Self { value, field_is_missing }
    }
}

pub struct MaterializedFieldValueReader_Companion {
    pub default: Inferred,
}

impl MaterializedFieldValueReader_Companion {
    pub fn new() -> Self {
        Self { default: todo!("translate ObjectLiteralExpression at Kotlin line 59") }
    }
}
