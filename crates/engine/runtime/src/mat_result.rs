// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/MatResult.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 5
pub struct MatResult {
    pub coverage: KeyTree,
    pub source: Result<Option<EngineObjectData>>,
    pub returned_coverage: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    pub launch_after_record: Box<dyn Fn() -> ()>,
}

impl MatResult {
    pub fn new(coverage: KeyTree, source: Result<Option<EngineObjectData>>, returned_coverage: Box<dyn Fn(Inferred) -> Option<Inferred>>, launch_after_record: Box<dyn Fn() -> ()>) -> Self {
        Self { coverage, source, returned_coverage, launch_after_record }
    }
}
