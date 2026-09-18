// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/NestedCancellationReportTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::chained_modern_gj_instrumentation::ChainedModernGJInstrumentation;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::transform_data_fetcher_result;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::lazy_engine_object_data::LazyEngineObjectData;
use crate::resolver_variable_definitions::ResolverVariableDefinitions;

// Kotlin line 63
pub struct NestedCancellationReportTest {

}

impl NestedCancellationReportTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ready_mat_fields_avoid_a_future_for_each_selected_field(&self, async_parent: bool, parent_managed: bool, list_parent: bool) {
        todo!("translate CallExpression at Kotlin line 71");
    }

    fn graph_ql(&self, schema: EngineSchema, handler: DataFetcherExceptionHandler, instrumentation: ViaductModernGJInstrumentation) -> GraphQL {
        let factory = ViaductExecutionStrategy::factory::Impl::new(handler, ExecutionParameters::Factory::new(QueryPlanFactory::default), AccessCheckRunner::new(DefaultCoroutineInterop), DefaultCoroutineInterop, false);
        return GraphQL::new_graph_ql(schema.schema)::query_execution_strategy(factory.create(false))::instrumentation(ChainedModernGJInstrumentation::new(vec![instrumentation]))::build();
    }

    fn reports_after_cancelling_nested_caller(&self, parent: Parent) -> Reports {
        let inner_handler = RecordingHandler::new();
        let inner_instrumentation = RecordingFetchInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 209");
        return Reports::new(inner_handler.seen.to_list(), inner_instrumentation.failures.to_list());
    }

    pub fn cancelled_nested_query_does_not_report_asynchronous_scalar_transformation_errors(&self, mat: bool) {
        let handler = RecordingHandler::new();
        let recording = RecordingFetchInstrumentation::new();
        todo!("translate CallExpression at Kotlin line 278");
        assert_eq!(vec![], handler.seen);
        assert_eq!(vec![], recording.failures);
    }

    pub fn object_fetch_completion_failures_follow_existing_recovery_behavior(&self, mat: bool, is_list: bool) {
        todo!("translate CallExpression at Kotlin line 366");
    }

    pub fn independent_future_cancellation_reports_a_field_error_and_preserves_its_sibling(&self, pre_completed: bool) {
        todo!("translate CallExpression at Kotlin line 460");
    }

    pub fn cancelling_a_nested_caller_does_not_report_its_pending_eager_field(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::eager).handled);
    }

    pub fn cancelling_a_nested_caller_does_not_report_children_of_its_pending_lazy_object(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::lazy).handled);
    }

    pub fn cancelling_a_nested_caller_does_not_report_fields_started_from_a_finished_coroutine(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::finished_coroutine).handled);
    }

    pub fn cancelling_a_nested_caller_does_not_fail_fetch_instrumentation_for_its_pending_eager_field(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::eager).instrumented);
    }

    pub fn cancelling_a_nested_caller_does_not_fail_fetch_instrumentation_for_children_of_its_pending_lazy_object(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::lazy).instrumented);
    }

    pub fn cancelling_a_nested_caller_does_not_fail_fetch_instrumentation_for_fields_started_from_a_finished_coroutine(&self) {
        assert_eq!(vec![], reports_after_cancelling_nested_caller(Parent::finished_coroutine).instrumented);
    }
}

pub struct NestedCancellationReportTest_RecordingHandler {
    pub seen: Inferred,
}

impl NestedCancellationReportTest_RecordingHandler {
    pub fn new() -> Self {
        Self { seen: CopyOnWriteArrayList::new() }
    }

    pub fn handle_exception(&self, handler_parameters: DataFetcherExceptionHandlerParameters) -> CompletableFuture<DataFetcherExceptionHandlerResult> {
        self.seen += todo!("translate StringTemplateExpression at Kotlin line 139");
        return SimpleDataFetcherExceptionHandler::new()::handle_exception(handler_parameters);
    }
}

pub struct NestedCancellationReportTest_RecordingFetchInstrumentation {
    pub failures: Inferred,
}

impl NestedCancellationReportTest_RecordingFetchInstrumentation {
    pub fn new() -> Self {
        Self { failures: CopyOnWriteArrayList::new() }
    }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> FieldFetchingInstrumentationContext { todo!("translate ObjectLiteralExpression at Kotlin line 151") }
}

pub struct NestedCancellationReportTest_Reports {
    pub handled: Vec<String>,
    pub instrumented: Vec<String>,
}

impl NestedCancellationReportTest_Reports {
    pub fn new(handled: Vec<String>, instrumented: Vec<String>) -> Self {
        Self { handled, instrumented }
    }
}

pub struct NestedCancellationReportTest_PendingLazyData {
    pub type_: GraphQLObjectType,
    pending: Deferred<()>,
}

impl NestedCancellationReportTest_PendingLazyData {
    pub fn new(type_: GraphQLObjectType, pending: Deferred<()>) -> Self {
        Self { type_, pending }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { error("unresolved".to_owned()) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { None }

    pub async fn fetch_selections(&self) -> Vec<String> { vec![] }

    pub async fn resolve_data(&self, selections: EngineSelectionSet, context: EngineExecutionContext) -> Option<EngineObjectData> {
        self.pending.await_();
        return None;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestedCancellationReportTest_Parent {
    EAGER,
    LAZY,
    FINISHED_COROUTINE
}
