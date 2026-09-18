// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/OptimizedChainedInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::chained_modern_gj_instrumentation::ChainedModernGJInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::as_standard_instrumentations;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 23
pub struct OptimizedChainedInstrumentation {
    pub viaduct_instrumentations: Vec<ViaductInstrumentationBase>,
    pub linked_instrumentations: Inferred,
    begin_field_instrumentations: Inferred,
    shadow_field_execution_instrumentations: Inferred,
    begin_field_fetch_instrumentations: Inferred,
    begin_field_fetching_instrumentations: Inferred,
    begin_field_complete_instrumentations: Inferred,
    begin_field_list_complete_instrumentations: Inferred,
    instrument_data_fetcher_instrumentations: Inferred,
    begin_fetch_object_instrumentations: Inferred,
    begin_complete_object_instrumentations: Inferred,
    instrument_access_check_instrumentations: Inferred,
    begin_node_fetching_instrumentations: Inferred,
}

impl OptimizedChainedInstrumentation {
    pub fn new(viaduct_instrumentations: Vec<ViaductInstrumentationBase>) -> Self {
        Self { viaduct_instrumentations, linked_instrumentations: linked_map_of(viaduct_instrumentations.zip(gj_instrumentations).to_typed_array()), begin_field_instrumentations: todo!("derive property at Kotlin line 28"), shadow_field_execution_instrumentations: todo!("derive property at Kotlin line 40"), begin_field_fetch_instrumentations: todo!("derive property at Kotlin line 64"), begin_field_fetching_instrumentations: todo!("derive property at Kotlin line 68"), begin_field_complete_instrumentations: todo!("derive property at Kotlin line 92"), begin_field_list_complete_instrumentations: todo!("derive property at Kotlin line 104"), instrument_data_fetcher_instrumentations: todo!("derive property at Kotlin line 116"), begin_fetch_object_instrumentations: todo!("derive property at Kotlin line 137"), begin_complete_object_instrumentations: todo!("derive property at Kotlin line 149"), instrument_access_check_instrumentations: todo!("derive property at Kotlin line 161"), begin_node_fetching_instrumentations: todo!("derive property at Kotlin line 179") }
    }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { todo!("translate CallExpression at Kotlin line 36") }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> {
        let instrumentations = self.shadow_field_execution_instrumentations;
        if instrumentations.len() == 1 {
            let instrumentation = instrumentations.first();
            return instrumentation.request_shadow_field_execution(parameters, get_state(instrumentation, state));
        };
        return ShadowFieldExecutionComparison::combine(instrumentations.todo!("translate CallExpression at Kotlin line 55"));
    }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> { todo!("translate CallExpression at Kotlin line 80") }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> { todo!("translate CallExpression at Kotlin line 88") }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { todo!("translate CallExpression at Kotlin line 100") }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { todo!("translate CallExpression at Kotlin line 112") }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> {
        let mut instrumented_data_fetcher = data_fetcher;
        todo!("translate ForExpression at Kotlin line 126");
        return instrumented_data_fetcher;
    }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> { todo!("translate CallExpression at Kotlin line 145") }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> { todo!("translate CallExpression at Kotlin line 157") }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        let mut instrumented_checker = checker_executor;
        todo!("translate ForExpression at Kotlin line 172");
        return instrumented_checker;
    }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { todo!("translate CallExpression at Kotlin line 187") }

    fn chain_contexts<T>(&self, instrumentations: Vec<ViaductModernGJInstrumentation>, begin: Box<dyn Fn(ViaductModernGJInstrumentation) -> Option<InstrumentationContext<T>>>) -> InstrumentationContext<T> {
        let mut first: Option<InstrumentationContext<T>> = None;
        let mut all: Option<ArrayList<InstrumentationContext<T>>> = None;
        todo!("translate ForExpression at Kotlin line 197");
        return todo!("translate WhenExpression at Kotlin line 207");
    }

    fn chain_field_fetching_contexts(&self, instrumentations: Vec<ViaductModernGJInstrumentation>, begin: Box<dyn Fn(ViaductModernGJInstrumentation) -> Option<FieldFetchingInstrumentationContext>>) -> FieldFetchingInstrumentationContext {
        let mut first: Option<FieldFetchingInstrumentationContext> = None;
        let mut all: Option<ArrayList<FieldFetchingInstrumentationContext>> = None;
        todo!("translate ForExpression at Kotlin line 220");
        return todo!("translate WhenExpression at Kotlin line 230");
    }

    fn map_instrumentations<T>(&self) -> Inferred { self.linked_instrumentations.todo!("translate CallExpression at Kotlin line 239").values }
}
