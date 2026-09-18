// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/ViaductExecutionResultImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_runtime::incremental_execution_result_impl::UpdateExecutionResultImpl;
use vd_shared_graphql::source_location::SourceLocation;
use vd_service_api::execution_result::CompletedEntry;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::graph_ql_error::GraphQLError;
use vd_service_api::execution_result::IncrementalEntry;
use vd_service_api::execution_result::PendingEntry;

// Kotlin line 21
pub struct StandardResultImpl {
    delegate: GJExecutionResult,
    pub errors: Inferred,
    pub is_data_present: Inferred,
    pub extensions: Inferred,
}

impl StandardResultImpl {
    pub fn new(delegate: GJExecutionResult) -> Self {
        Self { delegate, errors: delegate.errors.to_viaduct_errors(), is_data_present: todo!("derive property at Kotlin line 33"), extensions: todo!("derive property at Kotlin line 34") }
    }

    pub fn get_data(&self) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("translate WhenExpression at Kotlin line 26") }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 39
pub struct InitialResultImpl {
    delegate: IncrementalExecutionResult,
    pub errors: Inferred,
    pub pending: Vec<PendingEntry>,
    pub has_next: Inferred,
    pub extensions: Inferred,
}

impl InitialResultImpl {
    pub fn new(delegate: IncrementalExecutionResult) -> Self {
        Self { delegate, errors: delegate.errors.to_viaduct_errors(), pending: delegate.pending.map(todo!("translate CallableReferenceExpression at Kotlin line 45")), has_next: todo!("derive property at Kotlin line 46"), extensions: todo!("derive property at Kotlin line 47") }
    }

    pub fn get_data(&self) -> Option<HashMap<String, Option<KotlinAny>>> { self.delegate.get_data() }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 52
pub struct IncrementalUpdateImpl {
    delegate: Update,
    pub has_next: Inferred,
    pub incremental: Vec<IncrementalEntry>,
    pub completed: Vec<CompletedEntry>,
    pub pending: Vec<PendingEntry>,
}

impl IncrementalUpdateImpl {
    pub fn new(delegate: Update) -> Self {
        Self { delegate, has_next: todo!("derive property at Kotlin line 55"), incremental: delegate.incremental.todo!("translate CallExpression at Kotlin line 56"), completed: delegate.completed.map(todo!("translate CallableReferenceExpression at Kotlin line 61")), pending: delegate.pending.map(todo!("translate CallableReferenceExpression at Kotlin line 62")) }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 67
pub struct PendingEntryImpl {
    delegate: EnginePendingEntry,
    pub id: Inferred,
    pub path: Inferred,
    pub label: Inferred,
}

impl PendingEntryImpl {
    pub fn new(delegate: EnginePendingEntry) -> Self {
        Self { delegate, id: todo!("derive property at Kotlin line 70"), path: delegate.path.to_list(), label: todo!("derive property at Kotlin line 72") }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 77
pub struct CompletedEntryImpl {
    delegate: EngineCompletedEntry,
    pub id: Inferred,
    pub errors: Inferred,
}

impl CompletedEntryImpl {
    pub fn new(delegate: EngineCompletedEntry) -> Self {
        Self { delegate, id: todo!("derive property at Kotlin line 80"), errors: delegate.errors.to_viaduct_errors() }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 86
pub struct ObjectIncrementalEntryImpl {
    delegate: Object,
    pub id: Inferred,
    pub data: Inferred,
    pub errors: Inferred,
    pub sub_path: Inferred,
}

impl ObjectIncrementalEntryImpl {
    pub fn new(delegate: Object) -> Self {
        Self { delegate, id: todo!("derive property at Kotlin line 89"), data: todo!("derive property at Kotlin line 90"), errors: delegate.errors.to_viaduct_errors(), sub_path: todo!("translate SafeQualifiedExpression at Kotlin line 92") }
    }

    pub fn to_specification(&self) -> HashMap<String, Option<KotlinAny>> { self.delegate.to_specification() }
}

// Kotlin line 97
pub fn to_execution_result(receiver: Update) -> Update { IncrementalUpdateImpl::new(self) }

// Kotlin line 99
pub fn to_execution_result(receiver: IncrementalExecutionResult) -> Initial { InitialResultImpl::new(self) }

// Kotlin line 101
pub fn to_execution_results(receiver: GJExecutionResult) -> Flow<ExecutionResult> { todo!("translate CallExpression at Kotlin line 102") }

// Kotlin line 113
pub fn to_standard_execution_result(receiver: GJExecutionResult) -> Standard {
    if todo!("translate IsExpression at Kotlin line 114") {
        cancel();
        error("Expected a standard execution result".to_owned());
    };
    todo!("translate CallExpression at Kotlin line 118");
    return StandardResultImpl::new(self);
}

// Kotlin line 122
pub fn to_execution_result(receiver: GJExecutionResult) -> ExecutionResult { todo!("translate WhenExpression at Kotlin line 123") }

// Kotlin line 128
pub fn with_sorted_errors(receiver: GJExecutionResult) -> GJExecutionResult {
    let original_errors = errors;
    let sorted_errors = original_errors.sorted_for_response();
    return if todo!("translate BinaryExpression at Kotlin line 131") { self } else { todo!("translate CallExpression at Kotlin line 131") };
}

// Kotlin line 134
fn with_sorted_errors(receiver: Update) -> Update {
    if incremental.todo!("translate CallExpression at Kotlin line 135") && completed.todo!("translate CallExpression at Kotlin line 135") { return self };
    return UpdateExecutionResultImpl::new(has_next, incremental.todo!("translate CallExpression at Kotlin line 139"), completed.todo!("translate CallExpression at Kotlin line 145"), pending);
}

// Kotlin line 150
pub fn error_order() -> Inferred { compare_by(todo!("translate LambdaExpression at Kotlin line 150"), todo!("translate LambdaExpression at Kotlin line 150")) }

// Kotlin line 152
fn sorted_for_response(receiver: Vec<GJGraphQLError>) -> Vec<GJGraphQLError> { if size < 2 { self } else { sorted_with(error_order) } }

// Kotlin line 154
fn to_viaduct_errors(receiver: Vec<GJGraphQLError>) -> Vec<GraphQLError> { todo!("translate CallExpression at Kotlin line 155") }
