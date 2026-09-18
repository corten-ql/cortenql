// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/OperationCancellationContract.kt
use std::collections::{HashMap, HashSet};
use crate::engine::Engine;
use crate::engine_execution_context::EngineExecutionContext;
use crate::execution_input::ExecutionInput;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::resolve_selection_set_options::ResolveSelectionSetOptions;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::resolver_test_dsl::from_dsl;

// Kotlin line 48
pub trait OperationCancellationContract {
    fn sites_not_cancelled(&self) -> HashSet<CancellationSite> { HashSet::new() }
    fn run_cancellation_test(&self, module: EngineTestModule, block: Inferred);
    fn cancelling_the_calling_coroutine_stops_an_entered_resolver_and_produces_no_result(&self) {
        let work = TenantWork::new();
        todo!("translate CallExpression at Kotlin line 64");
    }
    fn cancelling_an_incremental_result_or_its_updates_stops_deferred_work(&self, collect_updates: bool) {
        let work = TenantWork::new();
        todo!("translate CallExpression at Kotlin line 80");
    }
    fn cancellation_reaches_nested_resolution_and_leaves_a_concurrent_operation_running(&self, nested: OperationType) {
        let cancelled = NestedControl::new("cancelled".to_owned(), nested);
        let survivor = NestedControl::new("survivor".to_owned(), nested);
        todo!("translate CallExpression at Kotlin line 106");
    }
    fn cancellation_interrupts_a_mutation_while_response_completion_waits_for_it(&self) {
        let control = NestedControl::new("mutation".to_owned(), Engine::operation_type::mutation);
        todo!("translate CallExpression at Kotlin line 133");
    }
    fn cancellation_stops_checkers_variables_providers_and_batch_resolvers(&self, kind: String) {
        let work = TenantWork::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 150");
        let query = todo!("translate WhenExpression at Kotlin line 201");
        todo!("translate CallExpression at Kotlin line 209");
    }
    fn cancellation_reaches_every_kind_of_work_in_flight_and_each_runs_its_finally_block(&self) {
        let sites = CancellationSite::values()::todo!("translate CallExpression at Kotlin line 223");
        let witnesses = CancellationSite::values()::todo!("translate CallExpression at Kotlin line 224");
        let query = sites.todo!("translate CallExpression at Kotlin line 225").distinct().join_to_string(" ".to_owned(), "{ ".to_owned(), " }".to_owned());
        todo!("translate CallExpression at Kotlin line 226");
    }
    fn work_whose_dependency_ends_after_cancellation_never_starts(&self, batched: bool) {
        let dependency_entered = CompletableDeferred::new();
        let dependency_returned = CompletableDeferred::new();
        let dependent_entered = CompletableDeferred::new();
        let module = todo!("translate CallExpression at Kotlin line 248");
        todo!("translate CallExpression at Kotlin line 277");
    }
    fn a_batch_not_yet_dispatched_when_its_operation_is_cancelled_is_never_dispatched(&self, cancel: bool) {
        let blocker_entered = CompletableDeferred::new();
        let release_blocker = CountDownLatch::new(1);
        let batch_entered = CompletableDeferred::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 296");
        todo!("translate CallExpression at Kotlin line 316");
    }
    fn work_that_tenant_code_launches_into_its_own_scope_keeps_running(&self) {
        let work = TenantWork::new();
        let tenant_scope = CoroutineScope::new(Dispatchers::default + Job::new());
        let tenant_job = CompletableDeferred::new();
        let finish_tenant_job = CompletableDeferred::new();
        todo!("translate TryExpression at Kotlin line 350");
    }
    fn the_canceller_does_not_wait_for_tenant_cleanup(&self) {
        let entered = CompletableDeferred::new();
        let cleanup_started = CompletableDeferred::new();
        let finish_cleanup = CompletableDeferred::new();
        let cleanup_finished = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 383");
    }
    fn effects_of_a_mutation_field_that_completed_before_cancellation_remain(&self) {
        let effects = CopyOnWriteArrayList::new();
        let work = TenantWork::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 417");
        todo!("translate CallExpression at Kotlin line 437");
    }
    fn a_cancellation_exception_thrown_by_tenant_code_is_a_field_error_and_does_not_cancel_the_operation(&self) {
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 452");
        todo!("translate CallExpression at Kotlin line 457");
    }
    fn tenant_code_that_cancels_the_coroutine_it_runs_on_fails_its_own_field_and_does_not_cancel_the_operation(&self, kind: String) {
        todo!("translate NamedFunction at Kotlin line 469");
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 473");
        todo!("translate DestructuringDeclaration at Kotlin line 535");
        todo!("translate CallExpression at Kotlin line 545");
    }
    fn a_batch_resolver_that_cancels_the_coroutine_it_runs_on_fails_every_field_in_its_batch_and_does_not_cancel_the_operation(&self) {
        let batch_sizes = CopyOnWriteArrayList::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 555");
        todo!("translate CallExpression at Kotlin line 574");
    }
    fn a_node_batch_resolver_that_cancels_the_coroutine_it_runs_on_fails_every_node_in_its_batch_and_does_not_cancel_the_operation(&self) {
        let batch_sizes = CopyOnWriteArrayList::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 592");
        todo!("translate CallExpression at Kotlin line 616");
    }
    fn a_mutation_checker_that_cancels_the_coroutine_it_runs_on_fails_its_own_mutation_and_later_mutations_still_run(&self, kind: String) {
        todo!("translate NamedFunction at Kotlin line 634");
        let effects = CopyOnWriteArrayList::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 639");
        todo!("translate DestructuringDeclaration at Kotlin line 661");
        todo!("translate CallExpression at Kotlin line 662");
    }
    fn a_nested_mutation_stops_before_its_locally_cancelled_caller_can_start_another(&self) {
        let first_started = CompletableDeferred::new();
        let cleanup_started = CompletableDeferred::new();
        let finish_cleanup = CompletableDeferred::new();
        let first_stopped = CompletableDeferred::new();
        let first_stopped_when_second_started = CompletableDeferred::new();
        let module = todo!("translate CallExpression at Kotlin line 677");
        todo!("translate CallExpression at Kotlin line 715");
    }
}

// Kotlin line 737
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancellationSite {
    FIELD_RESOLVER,
    FIELD_CHECKER,
    TYPE_CHECKER,
    VARIABLES_PROVIDER,
    BATCH_RESOLVER,
    NESTED_CALLER,
    NESTED_QUERY
}

// Kotlin line 747
pub struct ObservedExecution {
    pub scope: CoroutineScope,
    pub call: Box<dyn Fn() -> Option<KotlinAny>>,
    outcome: Inferred,
    pub job: Job,
}

impl ObservedExecution {
    pub fn new(scope: CoroutineScope, call: Box<dyn Fn() -> Option<KotlinAny>>) -> Self {
        Self { scope, call, outcome: CompletableDeferred::new(), job: scope.todo!("translate CallExpression at Kotlin line 750") }
    }

    pub async fn cancel_and_assert_no_result(&self) {
        self.job.cancel_and_join();
        let ended = self.outcome.await_();
        assert!(todo!("translate IsExpression at Kotlin line 755"), format!("execute did not end in cancellation: {}", ended));
    }
}

// Kotlin line 759
fn observe_execution(receiver: CoroutineScope, engine: Engine, input: ExecutionInput) -> Inferred { todo!("translate CallExpression at Kotlin line 762") }

// Kotlin line 764
pub struct CleanupWitness {
    pub entered: Inferred,
    pub cleaned_up: Inferred,
}

impl CleanupWitness {
    pub fn new() -> Self {
        Self { entered: CompletableDeferred::new(), cleaned_up: CompletableDeferred::new() }
    }

    pub async fn suspend_until_cancelled(&self) -> ! {
        self.entered.complete(Unit);
        todo!("translate TryExpression at Kotlin line 770");
    }
}

// Kotlin line 778
fn every_site_module(witnesses: HashMap<CancellationSite, CleanupWitness>) -> EngineTestModule { EngineTestModule::todo!("translate CallExpression at Kotlin line 779") }

// Kotlin line 836
pub struct TenantWork {
    pub entered: Inferred,
    pub release: Inferred,
    pub cancelled: Inferred,
}

impl TenantWork {
    pub fn new() -> Self {
        Self { entered: CompletableDeferred::new(), release: CompletableDeferred::new(), cancelled: CompletableDeferred::new() }
    }

    pub async fn run<T>(&self, value: T) -> T {
        self.entered.complete(Unit);
        todo!("translate TryExpression at Kotlin line 843");
        return value;
    }
}

// Kotlin line 853
pub struct NestedControl {
    pub value: String,
    pub nested_type: OperationType,
    pub nested: Inferred,
    pub outer_cancelled: Inferred,
}

impl NestedControl {
    pub fn new(value: String, nested_type: OperationType) -> Self {
        Self { value, nested_type, nested: TenantWork::new(), outer_cancelled: CompletableDeferred::new() }
    }
}

// Kotlin line 858
fn input(query: String) -> Inferred { ExecutionInput::new(query, Any::new()) }

// Kotlin line 860
fn single_field_module(resolve: Box<dyn Fn() -> String>) -> EngineTestModule { todo!("translate CallExpression at Kotlin line 861") }

// Kotlin line 867
async fn nested_mutation(receiver: EngineExecutionContext, field: String) -> Option<KotlinAny> { engine.resolve_selection_set(require_not_null(execution_handle), engine_selection_set_factory.engine_selection_set("Mutation".to_owned(), field, HashMap::new()), ResolveSelectionSetOptions::mutation).get(field) }

// Kotlin line 874
fn nested_module() -> EngineTestModule { EngineTestModule::todo!("translate CallExpression at Kotlin line 875") }
