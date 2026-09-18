// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/ConditionallyEnabledInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::instrument_node_fetching_parameters::InstrumentNodeFetchingParameters;
use vd_engine_api::viaduct_instrumentation_adapter::ViaductInstrumentationAdapter;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 28
pub struct ConditionallyEnabledInstrumentation {
    pub as_standard_instrumentation: Inferred,
}

impl ConditionallyEnabledInstrumentation {
    pub fn new() -> Self {
        Self { as_standard_instrumentation: todo!("derive property at Kotlin line 43") }
    }

    pub fn is_instrumentation_enabled(&self, execution_input: ExecutionInput) -> bool { todo!("missing body at Kotlin line 37") }
}

// Kotlin line 46
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalState {
    pub enabled: bool,
    pub delegate: Option<InstrumentationState>,
}

impl ConditionalState {
    pub fn new(enabled: bool, delegate: Option<InstrumentationState>) -> Self {
        Self { enabled, delegate }
    }
}

// Kotlin line 54
fn with_conditional<T>(receiver: Option<InstrumentationState>, fn_: Box<dyn Fn(bool, Option<InstrumentationState>) -> T>) -> T {
    let c = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 56");
    return fn_(todo!("translate SafeQualifiedExpression at Kotlin line 57") == true, todo!("translate SafeQualifiedExpression at Kotlin line 57"));
}

// Kotlin line 60
pub struct ConditionallyEnabledInstrumentationAdapter {
    instrumentation: ConditionallyEnabledInstrumentation,
}

impl ConditionallyEnabledInstrumentationAdapter {
    pub fn new(instrumentation: ConditionallyEnabledInstrumentation) -> Self {
        Self { instrumentation }
    }

    pub fn create_state_async(&self, parameters: InstrumentationCreateStateParameters) -> Option<CompletableFuture<Option<InstrumentationState>>> {
        let enabled = self.instrumentation.is_instrumentation_enabled(parameters.execution_input);
        let inner_future = if enabled {
            todo!("translate SuperExpression at Kotlin line 69").create_state_async(parameters);
        } else {
            default.create_state_async(parameters);
        };
        let safe_future = inner_future.unwrap_or_else(|| CompletableFuture::completed_future(None));
        return safe_future.todo!("translate CallExpression at Kotlin line 74");
    }

    fn dispatch<T>(&self, state: Option<InstrumentationState>, when_enabled: Box<dyn Fn(Option<InstrumentationState>) -> T>, when_disabled: Box<dyn Fn(Option<InstrumentationState>) -> T>) -> T { state.todo!("translate CallExpression at Kotlin line 83") }

    pub fn begin_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 92"), todo!("translate LambdaExpression at Kotlin line 93")) }

    pub fn begin_incremental_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 101"), todo!("translate LambdaExpression at Kotlin line 102")) }

    pub fn instrument_execution_group_result(&self, result: ExecutionResult, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> ExecutionResult { dispatch(state, todo!("translate LambdaExpression at Kotlin line 112"), todo!("translate LambdaExpression at Kotlin line 113")) }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 121"), todo!("translate LambdaExpression at Kotlin line 122")) }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 130"), todo!("translate LambdaExpression at Kotlin line 131")) }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 141"), todo!("translate LambdaExpression at Kotlin line 142")) }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 150"), todo!("translate LambdaExpression at Kotlin line 151")) }

    pub fn begin_parse(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 159"), todo!("translate LambdaExpression at Kotlin line 160")) }

    pub fn begin_validation(&self, parameters: InstrumentationValidationParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 168"), todo!("translate LambdaExpression at Kotlin line 169")) }

    pub fn begin_execute_operation(&self, parameters: InstrumentationExecuteOperationParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 177"), todo!("translate LambdaExpression at Kotlin line 178")) }

    pub fn begin_execution_strategy(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 186"), todo!("translate LambdaExpression at Kotlin line 187")) }

    pub fn begin_subscribed_field_event(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 195"), todo!("translate LambdaExpression at Kotlin line 196")) }

    pub fn instrument_execution_input(&self, execution_input: ExecutionInput, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 205"), todo!("translate LambdaExpression at Kotlin line 206")) }

    pub fn instrument_document_and_variables(&self, document_and_variables: DocumentAndVariables, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 215"), todo!("translate LambdaExpression at Kotlin line 216")) }

    pub fn instrument_schema(&self, schema: GraphQLSchema, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 225"), todo!("translate LambdaExpression at Kotlin line 226")) }

    pub fn instrument_execution_context(&self, execution_context: ExecutionContext, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 235"), todo!("translate LambdaExpression at Kotlin line 236")) }

    pub fn instrument_execution_result(&self, execution_result: ExecutionResult, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 245"), todo!("translate LambdaExpression at Kotlin line 246")) }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 255"), todo!("translate LambdaExpression at Kotlin line 256")) }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 264"), todo!("translate LambdaExpression at Kotlin line 265")) }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> { dispatch(state, todo!("translate LambdaExpression at Kotlin line 275"), todo!("translate LambdaExpression at Kotlin line 276")) }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 284"), todo!("translate LambdaExpression at Kotlin line 285")) }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 295"), todo!("translate LambdaExpression at Kotlin line 296")) }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 304"), todo!("translate LambdaExpression at Kotlin line 305")) }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Inferred { dispatch(state, todo!("translate LambdaExpression at Kotlin line 313"), todo!("translate LambdaExpression at Kotlin line 314")) }
}
