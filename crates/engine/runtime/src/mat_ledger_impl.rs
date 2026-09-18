// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MatLedgerImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::key_tree::KeyTree;
use crate::mat::Mat;
use crate::mat_ledger::MatLedger;
use crate::mat_path::MatPath;
use crate::mat_result::MatResult;
use crate::key_tree::subtree_at;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 24
pub struct MatLedgerImpl {
    mat: Mat,
    field_value_reader: MaterializedFieldValueReader,
    mutex: Inferred,
    state: State,
}

impl MatLedgerImpl {
    pub fn new(mat: Mat, field_value_reader: MaterializedFieldValueReader) -> Self {
        Self { mat, field_value_reader, mutex: Mutex::new(), state: State::new() }
    }

    pub fn initialize(&self, result: MatResult) {
        todo!("translate CallExpression at Kotlin line 63");
        todo!("translate TryExpression at Kotlin line 64");
        result.launch_after_record();
    }

    pub async fn materialize_initial(&self, requested: KeyTree, selection_handle: ExecutionHandle) -> MatResult {
        let reservation = self.mutex.todo!("translate CallExpression at Kotlin line 83");
        return invoke_and_record(reservation, selection_handle);
    }

    async fn invoke_and_record(&self, reservation: Pending, selection_handle: ExecutionHandle) -> MatResult {
        let result = todo!("translate TryExpression at Kotlin line 101");
        complete_success(reservation, result);
        return result;
    }

    async fn complete_success(&self, reservation: Pending, result: MatResult) {
        todo!("translate CallExpression at Kotlin line 127");
    }

    async fn complete_failure(&self, reservation: Pending, failure: KotlinError) {
        todo!("translate CallExpression at Kotlin line 145");
    }

    pub async fn ensure_coverage(&self, requested: KeyTree, selection_handle: ExecutionHandle) {
        todo!("translate WhileExpression at Kotlin line 169");
    }

    pub fn covers(&self, requested: KeyTree) -> bool { requested.is_covered_by(self.state.coverage) }

    fn build_coverage_action_unsafe(&self, requested: KeyTree) -> CoverageAction {
        let missing = requested - self.state.coverage;
        if missing.is_empty() {
            return CoverageAction::complete;
        };
        let unreserved = self.state.pendings.todo!("translate CallExpression at Kotlin line 191");
        if !unreserved.is_empty() {
            return CoverageAction::Invoke::new(reserve_unsafe(unreserved));
        };
        let overlapping = check_not_null(self.state.pendings.todo!("translate CallExpression at Kotlin line 199"));
        return CoverageAction::Await::new(overlapping.completion);
    }

    async fn inspect_returned_coverage(&self) -> bool {
        if self.state.results.todo!("translate CallExpression at Kotlin line 214") { return false };
        let uninspected = self.state.results.todo!("translate CallExpression at Kotlin line 215");
        let walked = uninspected.todo!("translate CallExpression at Kotlin line 216");
        return self.mutex.todo!("translate CallExpression at Kotlin line 226");
    }

    fn reserve_unsafe(&self, requested: KeyTree) -> Pending {
        assert!(!requested.is_empty());
        let pending = Pending::new(requested);
        self.state = self.state.add(pending);
        return pending;
    }

    fn check_uninitialized_unsafe(&self) {
        todo!("translate CallExpression at Kotlin line 255");
    }

    pub async fn resolve_source(&self, path: MatPath, key: Key) -> Source {
        let mut snapshot = self.state;
        let expected_root_type = snapshot.root_type.unwrap_or_else(|| path.root_type);
        require_materialized_type(path.root_type, expected_root_type);
        if needs_inspection(snapshot, path, key) {
            inspect_returned_coverage();
            snapshot = self.state;
        };
        let result = todo!("translate CallExpression at Kotlin line 283");
        return check_not_null(todo!("translate CallExpression at Kotlin line 287"));
    }

    pub fn resolve_source_if_ready(&self, path: MatPath, key: Key) -> Option<Source> {
        let snapshot = self.state;
        let expected_root_type = snapshot.root_type.unwrap_or_else(|| path.root_type);
        require_materialized_type(path.root_type, expected_root_type);
        if needs_inspection(snapshot, path, key) { return None };
        let result = result_for(snapshot, path, key).unwrap_or_else(|| return None);
        return todo!("translate CallExpression at Kotlin line 302");
    }

    fn needs_inspection(&self, snapshot: State, path: MatPath, key: Key) -> bool {
        let first_asked = snapshot.results.todo!("translate CallExpression at Kotlin line 312");
        let earlier = if first_asked < 0 { snapshot.results } else { snapshot.results.sub_list(0, first_asked) };
        return earlier.todo!("translate CallExpression at Kotlin line 314");
    }

    fn result_for(&self, snapshot: State, path: MatPath, key: Key) -> Option<MatResult> { todo!("translate SafeQualifiedExpression at Kotlin line 322") }

    fn read_source(&self, mat_result: MatResult, path: MatPath, expected_root_type: GraphQLObjectType, read: Box<dyn Fn(EngineObjectData, Key) -> Option<ReadResult>>) -> Option<Source> {
        let mut source: Option<KotlinAny> = mat_result.source.get_or_throw().unwrap_or_else(|| return MatLedger::source::Resolved::new(None));
        let mut expected_type = expected_root_type;
        todo!("translate ForExpression at Kotlin line 335");
        let eod = todo!("translate CallExpression at Kotlin line 359");
        require_materialized_type(eod, expected_type);
        return MatLedger::source::Resolved::new(eod);
    }

    fn require_materialized_type(&self, source: EngineObjectData, expected_type: GraphQLObjectType) -> Inferred { require_materialized_type(source.type_, expected_type) }

    fn require_materialized_type(&self, actual_type: GraphQLObjectType, expected_type: GraphQLObjectType) {
        if actual_type.name != expected_type.name {
            todo!("map exception to Result at Kotlin line 377");
        };
    }

    pub async fn subtree_at(&self, path: MatPath) -> KeyTree {
        inspect_returned_coverage();
        return self.state.coverage.subtree_at(path);
    }
}

pub struct MatLedgerImpl_Recorded {
    pub result: MatResult,
    pub returned: Option<KeyTree>,
    pub needs_inspection: bool,
}

impl MatLedgerImpl_Recorded {
    pub fn new(result: MatResult, returned: Option<KeyTree>) -> Self {
        Self { result, returned, needs_inspection: todo!("derive property at Kotlin line 399") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedgerImpl_State {
    pub results: Vec<Recorded>,
    pub coverage: KeyTree,
    pub root_type: Option<GraphQLObjectType>,
    pub pendings: Vec<Pending>,
}

impl MatLedgerImpl_State {
    pub fn new(results: Vec<Recorded>, coverage: KeyTree, root_type: Option<GraphQLObjectType>, pendings: Vec<Pending>) -> Self {
        Self { results, coverage, root_type, pendings }
    }

    pub fn record(&self, result: MatResult) -> State { copy(self.results + Recorded::new(result), self.coverage + result.coverage, self.root_type.unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 412"))) }

    pub fn remove(&self, pending: Pending) -> State { copy(self.pendings.todo!("translate CallExpression at Kotlin line 415")) }

    pub fn add(&self, pending: Pending) -> State { copy(self.pendings + pending) }
}

pub struct MatLedgerImpl_Pending {
    pub requested: KeyTree,
    pub completion: CompletableDeferred<()>,
}

impl MatLedgerImpl_Pending {
    pub fn new(requested: KeyTree, completion: CompletableDeferred<()>) -> Self {
        Self { requested, completion }
    }
}

pub trait MatLedgerImpl_CoverageAction {

}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedgerImpl_CoverageAction_Complete {

}

impl MatLedgerImpl_CoverageAction_Complete {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedgerImpl_CoverageAction_Await {
    pub promise: CompletableDeferred<()>,
}

impl MatLedgerImpl_CoverageAction_Await {
    pub fn new(promise: CompletableDeferred<()>) -> Self {
        Self { promise }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatLedgerImpl_CoverageAction_Invoke {
    pub pending: Pending,
}

impl MatLedgerImpl_CoverageAction_Invoke {
    pub fn new(pending: Pending) -> Self {
        Self { pending }
    }
}
