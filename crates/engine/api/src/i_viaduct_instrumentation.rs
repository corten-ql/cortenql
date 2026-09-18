// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/IViaductInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 33
pub trait ViaductInstrumentationBase {
    fn as_standard_instrumentation(&self) -> Inferred;
    fn as_standard_instrumentation(&self) -> Inferred { self.as_standard_instrumentation }
}

// Kotlin line 47
pub fn as_standard_instrumentations(receiver: Vec<ViaductInstrumentationBase>) -> Vec<ViaductModernGJInstrumentation> { self.todo!("translate CallExpression at Kotlin line 47") }

// Kotlin line 49
pub fn transform_data_fetcher_result(result: Option<KotlinAny>, transform: Box<dyn Fn(Option<KotlinAny>) -> Option<KotlinAny>>) -> Option<KotlinAny> {
    if todo!("translate IsExpression at Kotlin line 53") {
        return transform(result);
    };
    return result.todo!("translate CallExpression at Kotlin line 56");
}

// Kotlin line 65
pub trait IncrementalExecutionInstrumentationContext {
    fn on_initial_result(&self, result: ExecutionResult) {

    }
    fn on_update(&self, update: Update) {

    }
    fn on_completed(&self, throwable: Option<KotlinError>) {

    }
}

// Kotlin line 84
pub trait IViaductInstrumentation {
    fn default(&self) -> Instrumentation { SimplePerformantInstrumentation::instance }
    fn create_state(&self, parameters: InstrumentationCreateStateParameters) -> Option<InstrumentationState> { None }
    fn begin_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.default.begin_execution(parameters, state) }
    fn begin_incremental_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<IncrementalExecutionInstrumentationContext> { None }
    fn instrument_execution_group_result(&self, result: ExecutionResult, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> ExecutionResult { result }
    fn begin_parse(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<Document>> { self.default.begin_parse(parameters, state) }
    fn begin_validation(&self, parameters: InstrumentationValidationParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<Vec<ValidationError>>> { self.default.begin_validation(parameters, state) }
    fn begin_execute_operation(&self, parameters: InstrumentationExecuteOperationParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.default.begin_execute_operation(parameters, state) }
    fn begin_execution_strategy(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Option<ExecutionStrategyInstrumentationContext> { self.default.begin_execution_strategy(parameters, state) }
    fn begin_subscribed_field_event(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> { self.default.begin_subscribed_field_event(parameters, state) }
    fn instrument_execution_input(&self, execution_input: ExecutionInput, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionInput { self.default.instrument_execution_input(execution_input, parameters, state) }
    fn instrument_document_and_variables(&self, document_and_variables: DocumentAndVariables, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> DocumentAndVariables { self.default.instrument_document_and_variables(document_and_variables, parameters, state) }
    fn instrument_schema(&self, schema: GraphQLSchema, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> GraphQLSchema { self.default.instrument_schema(schema, parameters, state) }
    fn instrument_execution_context(&self, execution_context: ExecutionContext, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionContext { self.default.instrument_execution_context(execution_context, parameters, state) }
    fn instrument_execution_result(&self, execution_result: ExecutionResult, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> CompletableFuture<ExecutionResult> { self.default.instrument_execution_result(execution_result, parameters, state) }
}

pub trait IViaductInstrumentation_WithBeginFieldExecution {
    fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>>;
}

pub trait IViaductInstrumentation_WithShadowFieldExecution {
    fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison>;
}

pub trait IViaductInstrumentation_WithBeginFieldFetch {
    fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>>;
}

pub trait IViaductInstrumentation_WithBeginFieldFetching {
    fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext>;
}

pub trait IViaductInstrumentation_WithBeginFieldCompletion {
    fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>>;
}

pub trait IViaductInstrumentation_WithBeginFieldListCompletion {
    fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>>;
}

pub trait IViaductInstrumentation_WithInstrumentDataFetcher {
    fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny>;
    fn transform_result(&self, data_fetcher: DataFetcher<KotlinAny>, transform: Inferred) -> DataFetcher<KotlinAny> {
        return todo!("translate CallExpression at Kotlin line 235");
    }
}

pub trait IViaductInstrumentation_WithBeginFetchObject {
    fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()>;
}

pub trait IViaductInstrumentation_WithBeginCompleteObject {
    fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny>;
}

pub trait IViaductInstrumentation_WithBeginNodeFetching {
    fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>>;
}

pub trait IViaductInstrumentation_WithInstrumentAccessCheck {
    fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor;
}

pub struct IViaductInstrumentation_Companion {

}

impl IViaductInstrumentation_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn as_standard_instrumentations(&self, viaduct_instrumentations: Vec<ViaductInstrumentationBase>) -> Inferred { viaduct_instrumentations.as_standard_instrumentations() }
}
