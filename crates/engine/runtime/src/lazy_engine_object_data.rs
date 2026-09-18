// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/LazyEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 9
pub trait LazyEngineObjectData {
    async fn resolve_data(&self, selections: EngineSelectionSet, context: EngineExecutionContext) -> Option<EngineObjectData>;
}

// Kotlin line 24
pub struct ResolveOnce<T> {
    deferred: Inferred,
    called: Inferred,
}

impl<T> ResolveOnce<T> {
    pub fn new() -> Self {
        Self { deferred: CompletableDeferred::new(), called: AtomicBoolean::new(false) }
    }

    pub async fn await_(&self) -> T { self.deferred.await_() }

    pub async fn resolve(&self, block: Box<dyn Fn() -> T>) -> T {
        if !self.called.compare_and_set(false, true) {
            return self.deferred.await_();
        };
        todo!("translate TryExpression at Kotlin line 47");
    }
}
