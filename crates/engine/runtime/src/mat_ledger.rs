// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/MatLedger.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 7
pub trait MatLedger {
    async fn ensure_coverage(&self, requested: KeyTree, selection_handle: ExecutionHandle);
    async fn resolve_source(&self, path: MatPath, key: Key) -> Source;
    fn resolve_source_if_ready(&self, path: MatPath, key: Key) -> Option<Source> { None }
    async fn subtree_at(&self, path: MatPath) -> KeyTree;
    fn covers(&self, requested: KeyTree) -> bool { false }
}

pub trait MatLedger_Source {

}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedger_Source_Resolved {
    pub data: Option<EngineObjectData>,
}

impl MatLedger_Source_Resolved {
    pub fn new(data: Option<EngineObjectData>) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedger_Source_Missing {

}

impl MatLedger_Source_Missing {
    pub fn new() -> Self {
        Self {  }
    }
}
