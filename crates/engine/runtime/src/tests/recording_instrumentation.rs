// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/execution/RecordingInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;

// Kotlin line 17
pub struct RecordingInstrumentation {
    pub fetch_object_contexts: Inferred,
    pub field_execution_contexts: Inferred,
    pub field_fetching_contexts: Inferred,
    pub complete_object_contexts: Inferred,
    pub field_completion_contexts: Inferred,
    pub field_list_completion_contexts: Inferred,
    pub node_fetching_contexts: Inferred,
    pub data_fetching_environments: Inferred,
}

impl RecordingInstrumentation {
    pub fn new() -> Self {
        Self { fetch_object_contexts: ConcurrentLinkedQueue::new(), field_execution_contexts: ConcurrentLinkedQueue::new(), field_fetching_contexts: ConcurrentLinkedQueue::new(), complete_object_contexts: ConcurrentLinkedQueue::new(), field_completion_contexts: ConcurrentLinkedQueue::new(), field_list_completion_contexts: ConcurrentLinkedQueue::new(), node_fetching_contexts: ConcurrentLinkedQueue::new(), data_fetching_environments: ConcurrentLinkedQueue::new() }
    }

    pub fn reset(&self) {
        self.fetch_object_contexts.clear();
        self.field_execution_contexts.clear();
        self.field_fetching_contexts.clear();
        self.complete_object_contexts.clear();
        self.field_completion_contexts.clear();
        self.node_fetching_contexts.clear();
        self.data_fetching_environments.clear();
    }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.fetch_object_contexts.add(context);
        return context;
    }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.field_execution_contexts.add(context);
        return context;
    }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> {
        let context = RecordingFieldFetchingInstrumentationContext::new(parameters);
        self.field_fetching_contexts.add(context);
        return context;
    }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.complete_object_contexts.add(context);
        return context;
    }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.field_completion_contexts.add(context);
        return context;
    }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.field_list_completion_contexts.add(context);
        return context;
    }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        let context = RecordingInstrumentationContext::new(parameters);
        self.node_fetching_contexts.add(context);
        return context;
    }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> { todo!("translate CallExpression at Kotlin line 135") }
}

pub struct RecordingInstrumentation_RecordingInstrumentationContext<T> {
    pub parameters: KotlinAny,
    pub on_dispatched_called: Inferred,
    pub on_completed_called: Inferred,
    pub completed_value: Option<T>,
    pub completed_exception: Option<KotlinError>,
}

impl<T> RecordingInstrumentation_RecordingInstrumentationContext<T> {
    pub fn new(parameters: KotlinAny) -> Self {
        Self { parameters, on_dispatched_called: AtomicBoolean::new(false), on_completed_called: AtomicBoolean::new(false), completed_value: None, completed_exception: None }
    }

    pub fn on_dispatched(&self) {
        self.on_dispatched_called.set(true);
    }

    pub fn on_completed(&self, result: Option<T>, t: Option<KotlinError>) {
        self.on_completed_called.set(true);
        self.completed_value = result;
        self.completed_exception = t;
    }
}

pub struct RecordingInstrumentation_RecordingFieldFetchingInstrumentationContext {
    pub parameters: KotlinAny,
}

impl RecordingInstrumentation_RecordingFieldFetchingInstrumentationContext {
    pub fn new(parameters: KotlinAny) -> Self {
        Self { parameters }
    }
}
