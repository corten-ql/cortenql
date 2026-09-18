// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/ChainedInstrumentation.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 29
pub struct ChainedInstrumentation {
    pub instrumentations: Vec<Instrumentation>,
}

impl ChainedInstrumentation {
    pub fn new(instrumentations: Vec<Instrumentation>) -> Self {
        Self { instrumentations }
    }

    pub fn get_state(&self, instrumentation: Instrumentation, chained_state: Option<InstrumentationState>) -> Option<InstrumentationState> { todo!("translate SafeQualifiedExpression at Kotlin line 60") }

    pub fn create_state_async(&self, parameters: InstrumentationCreateStateParameters) -> Option<CompletableFuture<InstrumentationState>> {
        return Async::todo!("translate CallExpression at Kotlin line 63")::todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn begin_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> InstrumentationContext<ExecutionResult> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 76")) }

    pub fn begin_parse(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<Document>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 86")) }

    pub fn begin_validation(&self, parameters: InstrumentationValidationParameters, state: Option<InstrumentationState>) -> InstrumentationContext<Vec<ValidationError>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 96")) }

    pub fn begin_execute_operation(&self, parameters: InstrumentationExecuteOperationParameters, state: Option<InstrumentationState>) -> InstrumentationContext<ExecutionResult> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 106")) }

    pub fn begin_execution_strategy(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> Option<ExecutionStrategyInstrumentationContext> { ChainedExecutionStrategyInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 116")) }

    pub fn begin_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 126")) }

    pub fn begin_deferred_field(&self, parameters: Option<InstrumentationFieldParameters>, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 136")) }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> { ChainedFieldFetchingInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 146")) }

    pub fn begin_field_fetch(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 157")) }

    pub fn begin_field_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 168")) }

    pub fn begin_field_list_completion(&self, parameters: InstrumentationFieldCompleteParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { ChainedInstrumentationContext::new(self.instrumentations.todo!("translate CallExpression at Kotlin line 178")) }

    pub fn instrument_execution_input(&self, execution_input: ExecutionInput, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionInput {
        let mut instrumented_execution_input = execution_input;
        todo!("translate ForExpression at Kotlin line 189");
        return instrumented_execution_input;
    }

    pub fn instrument_document_and_variables(&self, document_and_variables: DocumentAndVariables, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> DocumentAndVariables {
        let mut instrumented_document_and_variables = document_and_variables;
        todo!("translate ForExpression at Kotlin line 206");
        return instrumented_document_and_variables;
    }

    pub fn instrument_schema(&self, schema: GraphQLSchema, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> GraphQLSchema {
        let mut instrumented_schema = schema;
        todo!("translate ForExpression at Kotlin line 223");
        return instrumented_schema;
    }

    pub fn instrument_execution_context(&self, execution_context: ExecutionContext, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionContext {
        let mut instrumented_execution_context = execution_context;
        todo!("translate ForExpression at Kotlin line 240");
        return instrumented_execution_context;
    }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> {
        let mut instrumented_data_fetcher = data_fetcher;
        todo!("translate ForExpression at Kotlin line 257");
        return instrumented_data_fetcher;
    }

    pub fn instrument_execution_result(&self, execution_result: ExecutionResult, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> CompletableFuture<ExecutionResult> {
        let results_future = Async::todo!("translate CallExpression at Kotlin line 274");
        return results_future.todo!("translate CallExpression at Kotlin line 288");
    }
}

pub struct ChainedInstrumentation_ChainedInstrumentationState {
    instrumentation_states: HashMap<Instrumentation, Option<InstrumentationState>>,
}

impl ChainedInstrumentation_ChainedInstrumentationState {
    pub fn new(instrumentation_states: HashMap<Instrumentation, Option<InstrumentationState>>) -> Self {
        Self { instrumentation_states }
    }

    pub fn get_state(&self, instrumentation: Instrumentation) -> Option<InstrumentationState> {
        return self.instrumentation_states[instrumentation];
    }
}

pub struct ChainedInstrumentation_ChainedInstrumentationContext<T> {
    contexts: Vec<Option<InstrumentationContext<T>>>,
}

impl<T> ChainedInstrumentation_ChainedInstrumentationContext<T> {
    pub fn new(contexts: Vec<Option<InstrumentationContext<T>>>) -> Self {
        Self { contexts }
    }

    pub fn on_dispatched(&self) {
        self.contexts.todo!("translate CallExpression at Kotlin line 305");
    }

    pub fn on_completed(&self, result: Option<T>, t: Option<KotlinError>) {
        self.contexts.todo!("translate CallExpression at Kotlin line 312");
    }
}

pub struct ChainedInstrumentation_ChainedExecutionStrategyInstrumentationContext {
    pub contexts: Vec<ExecutionStrategyInstrumentationContext>,
}

impl ChainedInstrumentation_ChainedExecutionStrategyInstrumentationContext {
    pub fn new(contexts: Vec<ExecutionStrategyInstrumentationContext>) -> Self {
        Self { contexts }
    }

    pub fn on_dispatched(&self) {
        self.contexts.todo!("translate CallExpression at Kotlin line 320");
    }

    pub fn on_completed(&self, result: Option<ExecutionResult>, t: Option<KotlinError>) {
        self.contexts.todo!("translate CallExpression at Kotlin line 327");
    }

    pub fn on_field_values_info(&self, field_value_info_list: Vec<FieldValueInfo>) {
        self.contexts.todo!("translate CallExpression at Kotlin line 331");
    }
}

pub struct ChainedInstrumentation_ChainedFieldFetchingInstrumentationContext {
    pub contexts: Vec<FieldFetchingInstrumentationContext>,
}

impl ChainedInstrumentation_ChainedFieldFetchingInstrumentationContext {
    pub fn new(contexts: Vec<FieldFetchingInstrumentationContext>) -> Self {
        Self { contexts }
    }

    pub fn on_dispatched(&self) {
        self.contexts.todo!("translate CallExpression at Kotlin line 341");
    }

    pub fn on_completed(&self, result: Option<KotlinAny>, t: Option<KotlinError>) {
        self.contexts.todo!("translate CallExpression at Kotlin line 348");
    }

    pub fn on_fetched_value(&self, fetched_value: Option<KotlinAny>) {
        self.contexts.todo!("translate CallExpression at Kotlin line 352");
    }
}
