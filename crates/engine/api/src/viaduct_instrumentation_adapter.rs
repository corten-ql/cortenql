// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/ViaductInstrumentationAdapter.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 32
pub struct ViaductInstrumentationAdapter {
    viaduct_instrumentation: IViaductInstrumentation,
}

impl ViaductInstrumentationAdapter {
    pub fn new(viaduct_instrumentation: IViaductInstrumentation) -> Self {
        Self { viaduct_instrumentation }
    }

    pub fn create_state_async(&self, parameters: InstrumentationCreateStateParameters) -> Option<CompletableFuture<Option<InstrumentationState>>> { CompletableFuture::completed_future(self.viaduct_instrumentation.create_state(parameters)) }

    pub fn begin_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.viaduct_instrumentation.begin_execution(parameters, state) }

    pub fn begin_incremental_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<IncrementalExecutionInstrumentationContext> { self.viaduct_instrumentation.begin_incremental_execution(parameters, state) }

    pub fn instrument_execution_group_result(&self, result: ExecutionResult, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> ExecutionResult { self.viaduct_instrumentation.instrument_execution_group_result(result, parameters, state) }

    pub fn begin_parse(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<Document>> { self.viaduct_instrumentation.begin_parse(parameters, state) }

    pub fn begin_validation(&self, parameters: InstrumentationValidationParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<Vec<ValidationError>>> { self.viaduct_instrumentation.begin_validation(parameters, state) }

    pub fn begin_execute_operation(&self, parameters: InstrumentationExecuteOperationParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.viaduct_instrumentation.begin_execute_operation(parameters, state) }

    pub fn begin_execution_strategy(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Option<ExecutionStrategyInstrumentationContext> { self.viaduct_instrumentation.begin_execution_strategy(parameters, state) }

    pub fn begin_subscribed_field_event(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.viaduct_instrumentation.begin_subscribed_field_event(parameters, state) }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { if todo!("translate IsExpression at Kotlin line 91") {
        self.viaduct_instrumentation.begin_field_execution(parameters, state);
    } else {
        default.begin_field_execution(parameters, state);
    } }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> { if todo!("translate IsExpression at Kotlin line 102") {
        self.viaduct_instrumentation.request_shadow_field_execution(parameters, state);
    } else {
        None;
    } }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> { todo!("translate WhenExpression at Kotlin line 112") }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { if todo!("translate IsExpression at Kotlin line 123") {
        self.viaduct_instrumentation.begin_field_fetch(parameters, state);
    } else {
        todo!("translate AnnotatedExpression at Kotlin line 126");
    } }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { if todo!("translate IsExpression at Kotlin line 134") {
        self.viaduct_instrumentation.begin_field_completion(parameters, state);
    } else {
        default.begin_field_completion(parameters, state);
    } }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { if todo!("translate IsExpression at Kotlin line 144") {
        self.viaduct_instrumentation.begin_field_list_completion(parameters, state);
    } else {
        default.begin_field_list_completion(parameters, state);
    } }

    pub fn instrument_execution_input(&self, execution_input: ExecutionInput, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionInput { self.viaduct_instrumentation.instrument_execution_input(execution_input, parameters, state) }

    pub fn instrument_document_and_variables(&self, document_and_variables: DocumentAndVariables, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> DocumentAndVariables { self.viaduct_instrumentation.instrument_document_and_variables(document_and_variables, parameters, state) }

    pub fn instrument_schema(&self, schema: GraphQLSchema, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> GraphQLSchema { self.viaduct_instrumentation.instrument_schema(schema, parameters, state) }

    pub fn instrument_execution_context(&self, execution_context: ExecutionContext, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionContext { self.viaduct_instrumentation.instrument_execution_context(execution_context, parameters, state) }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> { if todo!("translate IsExpression at Kotlin line 179") {
        self.viaduct_instrumentation.instrument_data_fetcher(data_fetcher, parameters, state);
    } else {
        default.instrument_data_fetcher(data_fetcher, parameters, state);
    } }

    pub fn instrument_execution_result(&self, execution_result: ExecutionResult, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> CompletableFuture<ExecutionResult> { self.viaduct_instrumentation.instrument_execution_result(execution_result, parameters, state) }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> { if todo!("translate IsExpression at Kotlin line 195") {
        self.viaduct_instrumentation.begin_fetch_object(parameters, state);
    } else {
        no_op();
    } }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> { if todo!("translate IsExpression at Kotlin line 205") {
        self.viaduct_instrumentation.begin_complete_object(parameters, state);
    } else {
        no_op();
    } }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        return if todo!("translate IsExpression at Kotlin line 217") {
            return self.viaduct_instrumentation.instrument_access_check(checker_executor, data_fetching_environment, parameters, state);
        } else {
            checker_executor;
        };
    }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        return if todo!("translate IsExpression at Kotlin line 228") {
            self.viaduct_instrumentation.begin_node_fetching(parameters, state);
        } else {
            no_op();
        };
    }
}

pub struct ViaductInstrumentationAdapter_Companion {
    pub default: Instrumentation,
}

impl ViaductInstrumentationAdapter_Companion {
    pub fn new() -> Self {
        Self { default: SimplePerformantInstrumentation::instance }
    }
}
