// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ShadowFieldExecutionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::standard_resolution_value::StandardResolutionValue;
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionComparison;
use vd_engine_api::shadow_field_execution::ShadowFieldExecutionResults;
use crate::field_resolver::FieldResolver;

// Kotlin line 49
pub struct ShadowFieldExecutionTest {

}

impl ShadowFieldExecutionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn fatal_shadow_resolver_failure_is_logged_without_cancelling_production(&self, wrapped: bool) {
        let fatal_error = NoSuchMethodError::new("missing shadow resolver method".to_owned());
        let failure = if wrapped { CompletionException::new(fatal_error) } else { fatal_error };
        let resolver_calls = AtomicInteger::new();
        let comparison_calls = AtomicInteger::new();
        let production_request_job = CompletableDeferred::new();
        let shadow_started = CompletableDeferred::new();
        let fail_shadow = CompletableDeferred::new();
        let events = todo!("translate CallExpression at Kotlin line 61");
        assert_eq!(2, resolver_calls.get());
        assert_eq!(0, comparison_calls.get());
        assert_eq!(1, events.len(), "Expected the fatal shadow failure to be logged exactly once".to_owned());
        let logged_cause = todo!("translate CallExpression at Kotlin line 113").last();
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 114").java.name, logged_cause.class_name);
        assert_eq!(fatal_error.message, logged_cause.message);
    }

    pub fn shadow_execution_is_rejected_for_mutation_root_fields(&self) {
        let resolver_calls = AtomicInteger::new();
        let comparison_calls = AtomicInteger::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 124"), todo!("translate LambdaExpression at Kotlin line 125"));
        todo!("translate CallExpression at Kotlin line 128").todo!("translate CallExpression at Kotlin line 142");
        assert_eq!(1, resolver_calls.get());
        assert_eq!(0, comparison_calls.get());
    }

    pub fn shadow_execution_is_rejected_for_subscription_root_fields(&self) {
        let resolver_calls = AtomicInteger::new();
        let comparison_calls = AtomicInteger::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 162"), todo!("translate LambdaExpression at Kotlin line 163"));
        todo!("translate CallExpression at Kotlin line 166").todo!("translate CallExpression at Kotlin line 180");
        assert_eq!(1, resolver_calls.get());
        assert_eq!(0, comparison_calls.get());
    }

    pub fn shadow_execution_is_rejected_for_mutation_namespace_fields(&self) {
        let resolver_calls = AtomicInteger::new();
        let comparison_calls = AtomicInteger::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 200"), todo!("translate LambdaExpression at Kotlin line 201"));
        todo!("translate CallExpression at Kotlin line 204").todo!("translate CallExpression at Kotlin line 219");
        assert_eq!(1, resolver_calls.get());
        assert_eq!(0, comparison_calls.get());
    }

    pub fn shadow_execution_remains_enabled_for_ordinary_fields_reached_from_a_mutation(&self) {
        let resolver_calls = AtomicInteger::new();
        let comparison_calls = AtomicInteger::new();
        let comparison_completed = CompletableDeferred::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 240"), todo!("translate LambdaExpression at Kotlin line 241"));
        todo!("translate CallExpression at Kotlin line 247").todo!("translate CallExpression at Kotlin line 283");
        assert_eq!(2, resolver_calls.get());
        assert_eq!(1, comparison_calls.get());
    }

    pub fn shadow_comparison_preserves_data_and_graph_ql_errors_returned_by_resolver(&self) {
        let results = AtomicReference::new();
        let comparison_completed = CompletableDeferred::new();
        let error = GraphqlErrorBuilder::new_error()::message("resolver warning".to_owned())::build();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 306"), todo!("translate LambdaExpression at Kotlin line 307"));
        todo!("translate CallExpression at Kotlin line 313").todo!("translate CallExpression at Kotlin line 337");
        assert_eq!("resolved value".to_owned(), results.get().production.raw_value.get_or_throw());
        assert_eq!("resolved value".to_owned(), results.get().shadow.raw_value.get_or_throw());
        assert_eq!(vec!["resolver warning".to_owned()], results.get().production.graphql_errors.todo!("translate CallExpression at Kotlin line 348"));
        assert_eq!(vec!["resolver warning".to_owned()], results.get().shadow.graphql_errors.todo!("translate CallExpression at Kotlin line 349"));
    }

    pub fn shadow_execution_preserves_parent_managed_routing(&self) {
        let results = AtomicReference::new();
        let comparison_completed = CompletableDeferred::new();
        let checker_inputs = ConcurrentLinkedQueue::new();
        let registered_resolver_calls = AtomicInteger::new();
        let nested_resolver_calls = AtomicInteger::new();
        let schema = schema_with_classic_fetcher();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 362"), todo!("translate LambdaExpression at Kotlin line 363"));
        todo!("translate CallExpression at Kotlin line 369").todo!("translate CallExpression at Kotlin line 420");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 433")), results.get().production.raw_value.get_or_throw());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 437")), results.get().shadow.raw_value.get_or_throw());
        assert_eq!(0, registered_resolver_calls.get());
        assert_eq!(vec!["checker-rss".to_owned(), "checker-rss".to_owned()], checker_inputs.sorted());
        assert_eq!(0, nested_resolver_calls.get());
    }

    pub fn shadow_execution_rejects_parent_fields(&self) {
        let results = AtomicReference::new();
        let comparison_completed = CompletableDeferred::new();
        let successful_resolver_calls = AtomicInteger::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 452"), todo!("translate LambdaExpression at Kotlin line 453"));
        todo!("translate CallExpression at Kotlin line 459").todo!("translate CallExpression at Kotlin line 506");
        assert_eq!("Airbnb".to_owned(), results.get().production.raw_value.get_or_throw());
        let shadow_failure = check_not_null(results.get().shadow.raw_value.exception_or_null());
        assert!(todo!("translate CallExpression at Kotlin line 521").todo!("translate CallExpression at Kotlin line 521"), format!("Expected an explicit unsupported @parent failure, got {}", shadow_failure));
        assert_eq!(1, successful_resolver_calls.get());
    }

    pub fn shadow_execution_request_isolates_ordinary_exceptions(&self) {
        let instrumentation = ThrowingShadowFieldExecutionRequestInstrumentation::new(IllegalStateException::new("request failed".to_owned()));
        todo!("translate CallExpression at Kotlin line 537").todo!("translate CallExpression at Kotlin line 539");
    }

    pub fn shadow_execution_request_propagates_errors(&self) {
        let fatal_error = AssertionError::new("fatal request failure".to_owned());
        let instrumentation = ThrowingShadowFieldExecutionRequestInstrumentation::new(fatal_error);
        todo!("translate CallExpression at Kotlin line 556").todo!("translate CallExpression at Kotlin line 558");
    }

    pub fn request_supervisor_isolates_shadow_comparison_failures(&self, fatal: bool) {
        let failure = if fatal { AssertionError::new("fatal comparison failure".to_owned()) } else { CancellationException::new("comparison cancelled".to_owned()) };
        let comparison_calls = AtomicInteger::new();
        let comparison_completed = CompletableDeferred::new();
        let instrumentation = ShadowFieldExecutionComparisonInstrumentation::new(todo!("translate BinaryExpression at Kotlin line 578"), todo!("translate LambdaExpression at Kotlin line 579"));
        let events = todo!("translate CallExpression at Kotlin line 586");
        assert_eq!(1, comparison_calls.get());
        assert_eq!(if fatal { 1 } else { 0 }, events.len(), format!("Unexpected number of logged shadow failures for fatal={}", fatal));
    }

    fn capture_shadow_failures(&self, block: Box<dyn Fn(CompletableDeferred<()>) -> ()>) -> Vec<ILoggingEvent> {
        let failure_logged = CompletableDeferred::new();
        let events = ConcurrentLinkedQueue::new();
        let logger = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 626");
        let appender = todo!("translate ObjectLiteralExpression at Kotlin line 627");
        appender.start();
        logger.add_appender(appender);
        todo!("translate TryExpression at Kotlin line 637");
    }

    fn schema_with_classic_fetcher(&self) -> EngineSchema {
        let base_schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 648").trim_indent());
        let classic_data_fetcher = todo!("translate CallExpression at Kotlin line 666");
        let code_registry = base_schema.schema.code_registry.todo!("translate CallExpression at Kotlin line 669");
        return EngineSchema::new(base_schema.schema.todo!("translate CallExpression at Kotlin line 677"));
    }
}

pub struct ShadowFieldExecutionTest_ShadowFieldExecutionComparisonInstrumentation {
    coordinate: (String, String),
    observer: Box<dyn Fn(ShadowFieldExecutionResults) -> ()>,
}

impl ShadowFieldExecutionTest_ShadowFieldExecutionComparisonInstrumentation {
    pub fn new(coordinate: (String, String), observer: Box<dyn Fn(ShadowFieldExecutionResults) -> ()>) -> Self {
        Self { coordinate, observer }
    }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> {
        let execution_step_info = parameters.execution_step_info;
        if todo!("translate BinaryExpression at Kotlin line 693") != self.coordinate {
            return None;
        };
        return ShadowFieldExecutionComparison::new(self.observer);
    }
}

pub struct ShadowFieldExecutionTest_ThrowingShadowFieldExecutionRequestInstrumentation {
    throwable: KotlinError,
}

impl ShadowFieldExecutionTest_ThrowingShadowFieldExecutionRequestInstrumentation {
    pub fn new(throwable: KotlinError) -> Self {
        Self { throwable }
    }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> { todo!("map exception to Result at Kotlin line 708") }
}
