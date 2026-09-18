// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/LedgerReader.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 9
pub trait LedgerReader {
    fn can_fetch(&self, key: Key) -> bool;
    async fn read(&self, key: Key) -> ReadResult;
    fn read_if_ready(&self, key: Key) -> Option<ReadResult> { None }
    async fn fetch_or_null(&self, key: Key) -> Option<KotlinAny> { read(key).value }
}

pub struct LedgerReader_Impl {
    ledger: MatLedger,
    path: MatPath,
    pub requested_shape: KeyTree,
    root_node_id: Option<String>,
    field_value_reader: MaterializedFieldValueReader,
    fetchable_keys: Inferred,
}

impl LedgerReader_Impl {
    pub fn new(ledger: MatLedger, path: MatPath, requested_shape: KeyTree, root_node_id: Option<String>, field_value_reader: MaterializedFieldValueReader) -> Self {
        Self { ledger, path, requested_shape, root_node_id, field_value_reader, fetchable_keys: todo!("translate SafeQualifiedExpression at Kotlin line 33").or_empty() }
    }

    pub fn can_fetch(&self, key: Key) -> bool { intrinsic_root_node_id(key) != None || todo!("translate BinaryExpression at Kotlin line 39") }

    pub async fn read(&self, key: Key) -> ReadResult {
        todo!("translate SafeQualifiedExpression at Kotlin line 42");
        let source = todo!("translate WhenExpression at Kotlin line 43");
        return self.field_value_reader.read(source, key.name, key.response_key);
    }

    pub fn read_if_ready(&self, key: Key) -> Option<ReadResult> {
        todo!("translate SafeQualifiedExpression at Kotlin line 53");
        let source = todo!("translate WhenExpression at Kotlin line 54");
        return self.field_value_reader.read_if_ready(source, key.name, key.response_key);
    }

    fn intrinsic_root_node_id(&self, key: Key) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 62") }
}

pub struct LedgerReader_Failed {
    error: KotlinError,
}

impl LedgerReader_Failed {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }

    pub fn can_fetch(&self, key: Key) -> bool { true }

    pub async fn read(&self, key: Key) -> ! { todo!("map exception to Result at Kotlin line 70") }

    pub fn read_if_ready(&self, key: Key) -> ! { todo!("map exception to Result at Kotlin line 72") }
}

pub struct LedgerReader_Companion {

}

impl LedgerReader_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ledger: MatLedger, path: MatPath, requested_shape: KeyTree, field_value_reader: MaterializedFieldValueReader, root_node_id: Option<String>) -> LedgerReader { Impl::new(ledger, path, requested_shape, root_node_id, field_value_reader) }

    pub fn failed(&self, error: KotlinError) -> LedgerReader { Failed::new(error) }
}
