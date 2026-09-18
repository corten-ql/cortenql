// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/IncrementalExecutionResultImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;

// Kotlin line 12
pub struct IncrementalExecutionResultImpl {
    initial_result: ExecutionResult,
    pub pending: Vec<PendingEntry>,
    pub has_next: bool,
    pub updates: Flow<Update>,
    cancel_execution: Box<dyn Fn() -> ()>,
}

impl IncrementalExecutionResultImpl {
    pub fn new(initial_result: ExecutionResult, pending: Vec<PendingEntry>, has_next: bool, updates: Flow<Update>, cancel_execution: Box<dyn Fn() -> ()>) -> Self {
        Self { initial_result, pending, has_next, updates, cancel_execution }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.initial_result.to_specification() + map_of(todo!("translate BinaryExpression at Kotlin line 19"), todo!("translate BinaryExpression at Kotlin line 19")) }

    pub fn cancel(&self) -> Inferred { cancel_execution() }

    pub fn transform(&self, builder_consumer: Consumer<Builder<KotlinAny>>) -> IncrementalExecutionResult { IncrementalExecutionResultImpl::new(self.initial_result.transform(builder_consumer), self.pending, self.has_next, self.updates, self.cancel_execution) }
}

// Kotlin line 27
pub struct UpdateExecutionResultImpl {
    pub has_next: bool,
    pub incremental: Vec<IncrementalEntry>,
    pub completed: Vec<CompletedEntry>,
    pub pending: Vec<PendingEntry>,
}

impl UpdateExecutionResultImpl {
    pub fn new(has_next: bool, incremental: Vec<IncrementalEntry>, completed: Vec<CompletedEntry>, pending: Vec<PendingEntry>) -> Self {
        Self { has_next, incremental, completed, pending }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 34") }
}
