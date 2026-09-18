// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/Mat.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;

// Kotlin line 5
pub trait Mat {
    async fn invoke(&self, key_tree: KeyTree, selection_handle: ExecutionHandle) -> MatResult;
}

pub struct Mat_Companion {
    pub null: Mat,
}

impl Mat_Companion {
    pub fn new() -> Self {
        Self { null: todo!("translate CallExpression at Kotlin line 25") }
    }
}
