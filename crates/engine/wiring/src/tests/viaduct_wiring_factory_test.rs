// Draft only. Source core/engine/wiring/src/test/kotlin/viaduct/engine/ViaductWiringFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_runtime::composite_local_context::CompositeLocalContext;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::resolver_output_context::ResolverOutputContext;
use vd_engine_runtime::resolver_output_context::ResolverOutputMissingFieldException;
use vd_service_api::error_reporter::ErrorReporter;

// Kotlin line 36
pub struct ViaductWiringFactoryTest {

}

impl ViaductWiringFactoryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_is_enabled(&self) {
        let subject = ViaductWiringFactory::new(DefaultCoroutineInterop);
        assert!(subject.provides_type_resolver(mockk()));
        assert!(subject.provides_type_resolver(mockk()));
        assert_not_null(ViaductWiringFactory::build_runtime_wiring(DefaultCoroutineInterop));
    }

    pub fn test_default_data_fetcher_fetches_properties(&self) {
        let subject = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let default_data_fetcher = subject.get_default_data_fetcher(mockk());
        let data_fetching_environment = todo!("translate CallExpression at Kotlin line 50");
        assert_eq!("bar".to_owned(), default_data_fetcher.get(data_fetching_environment));
    }

    pub fn default_data_fetcher_reports_a_missing_synchronous_field_and_returns_null(&self) {
        let reported_errors = vec![];
        let default_data_fetcher = data_fetcher();
        let source = sync_source(false);
        let request_context = Any::new();
        let result = default_data_fetcher.get(data_fetching_environment(source, resolver_output_context(reported_errors), request_context));
        assert_null(result);
        assert_eq!(1, reported_errors.len());
        let reported_error = reported_errors.single();
        assert_eq!("Resolver output did not contain requested field `Result.foo`".to_owned(), reported_error.message);
        assert_eq!("foo".to_owned(), reported_error.metadata.field_name);
        assert_eq!("Result".to_owned(), reported_error.metadata.parent_type);
        assert_eq!(false, reported_error.metadata.is_framework_error);
        assert_null(reported_error.metadata.resolvers);
        assert_same(request_context, reported_error.metadata.request_context);
        assert!(todo!("translate IsExpression at Kotlin line 83"));
    }

    pub fn default_data_fetcher_does_not_report_an_explicitly_null_synchronous_field(&self) {
        let reported_errors = vec![];
        let default_data_fetcher = data_fetcher();
        let source = sync_source(true);
        let result = default_data_fetcher.get(data_fetching_environment(source, resolver_output_context(reported_errors)));
        assert_null(result);
        assert!(reported_errors.is_empty());
    }

    pub fn default_data_fetcher_returns_a_field_error_for_a_missing_synchronous_field_when_enabled(&self) {
        let reported_errors = vec![];
        let source = sync_source(false);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 105");
        assert_null(result.data);
        assert_eq!(1, result.errors.len());
        assert_eq!("Resolver output did not contain requested field `Result.foo`".to_owned(), result.errors.single().message);
        assert_eq!(ResolverOutputMissingFieldException::graphql_error_code, result.errors.single().extensions["code".to_owned()]);
        assert_eq!(1, reported_errors.len());
    }

    pub fn default_data_fetcher_skips_presence_lookup_for_a_non_null_synchronous_field(&self) {
        let reported_errors = vec![];
        let default_data_fetcher = data_fetcher();
        let source = sync_source(false, "value".to_owned());
        let result = default_data_fetcher.get(data_fetching_environment(source, resolver_output_context(reported_errors)));
        assert_eq!("value".to_owned(), result);
        assert!(reported_errors.is_empty());
        todo!("translate CallExpression at Kotlin line 140");
    }

    pub fn default_data_fetcher_skips_presence_lookup_without_resolver_output_context(&self) {
        let default_data_fetcher = data_fetcher();
        let source = sync_source(false);
        let result = default_data_fetcher.get(data_fetching_environment(source, CompositeLocalContext::empty));
        assert_null(result);
        todo!("translate CallExpression at Kotlin line 151");
    }

    pub fn default_data_fetcher_reports_a_missing_asynchronous_field_and_returns_null(&self) {
        let reported_errors = vec![];
        let source = async_source(vec![]);
        let result = fetch_async(source, resolver_output_context(reported_errors));
        assert_null(result);
        assert_eq!(1, reported_errors.len());
        assert_null(reported_errors.single().metadata.resolvers);
    }

    pub fn default_data_fetcher_does_not_report_an_explicitly_null_asynchronous_field(&self) {
        let reported_errors = vec![];
        let source = async_source(vec!["foo".to_owned()]);
        let result = fetch_async(source, resolver_output_context(reported_errors));
        assert_null(result);
        assert!(reported_errors.is_empty());
    }

    pub fn synchronous_presence_lookup_failure_does_not_change_the_null_field_value(&self) {
        let reported_errors = vec![];
        let source = todo!("translate CallExpression at Kotlin line 180");
        let result = data_fetcher().get(data_fetching_environment(source, resolver_output_context(reported_errors)));
        assert_null(result);
        assert!(reported_errors.is_empty());
    }

    pub fn asynchronous_presence_lookup_failure_does_not_change_the_null_field_value(&self) {
        let reported_errors = vec![];
        let source = todo!("translate CallExpression at Kotlin line 197");
        let result = fetch_async(source, resolver_output_context(reported_errors));
        assert_null(result);
        assert!(reported_errors.is_empty());
    }

    pub fn default_data_fetcher_returns_null_when_missing_field_reporter_throws(&self) {
        let default_data_fetcher = ViaductWiringFactory::new(DefaultCoroutineInterop)::get_default_data_fetcher(mockk());
        let source = sync_source(false);
        let context = resolver_output_context(todo!("translate CallExpression at Kotlin line 216"));
        let result = default_data_fetcher.get(data_fetching_environment(source, context));
        assert_null(result);
    }

    pub fn default_data_fetcher_returns_a_field_error_when_enabled_and_reporter_throws(&self) {
        let source = sync_source(false);
        let context = resolver_output_context(todo!("translate CallExpression at Kotlin line 228"), true);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 232");
        assert_null(result.data);
        assert_eq!(1, result.errors.len());
        assert_eq!("Resolver output did not contain requested field `Result.foo`".to_owned(), result.errors.single().message);
        assert_eq!(ResolverOutputMissingFieldException::graphql_error_code, result.errors.single().extensions["code".to_owned()]);
    }

    pub fn type_resolvers_for_interfaces_return_resolved_engine_object_data_object_types(&self) {
        let subject = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let expected_object_type = mockk();
        let interface_resolver = subject.get_type_resolver(mockk());
        let actual_object_type = interface_resolver.get_type(todo!("translate CallExpression at Kotlin line 254"));
        assert_eq!(expected_object_type, actual_object_type);
    }

    pub fn type_resolvers_for_unions_return_resolved_engine_object_data_object_types(&self) {
        let subject = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let expected_object_type = mockk();
        let interface_resolver = subject.get_type_resolver(mockk());
        let actual_object_type = interface_resolver.get_type(todo!("translate CallExpression at Kotlin line 270"));
        assert_eq!(expected_object_type, actual_object_type);
    }

    pub fn type_resolvers_that_do_not_return_engine_object_data_throw(&self) {
        let subject = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let interface_resolver = subject.get_type_resolver(todo!("translate CallExpression at Kotlin line 284"));
        todo!("translate CallExpression at Kotlin line 291");
        let union_resolver = subject.get_type_resolver(todo!("translate CallExpression at Kotlin line 300"));
        todo!("translate CallExpression at Kotlin line 307");
    }

    fn data_fetcher(&self) -> Inferred { ViaductWiringFactory::new(DefaultCoroutineInterop)::get_default_data_fetcher(mockk()) }

    fn sync_source(&self, is_present: bool, value: Option<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 323") }

    fn async_source(&self, selections: Vec<String>) -> Inferred { todo!("translate CallExpression at Kotlin line 330") }

    fn fetch_async(&self, source: EngineObjectData, local_context: CompositeLocalContext) -> Option<KotlinAny> {
        let fetcher = data_fetcher();
        let environment = data_fetching_environment(source, local_context);
        let future = DefaultCoroutineInterop::todo!("translate CallExpression at Kotlin line 345")::todo!("translate CallExpression at Kotlin line 347");
        return future.to_completable_future().get(5, TimeUnit::seconds);
    }

    fn data_fetching_environment(&self, source: EngineObjectData, local_context: CompositeLocalContext, request_context: KotlinAny) -> Inferred { todo!("translate CallExpression at Kotlin line 356") }

    fn resolver_output_context(&self, reported_errors: Vec<ReportedError>, missing_field_errors_enabled: bool) -> Inferred { resolver_output_context(todo!("translate CallExpression at Kotlin line 369"), missing_field_errors_enabled) }

    fn resolver_output_context(&self, error_reporter: ErrorReporter, missing_field_errors_enabled: bool) -> Inferred { CompositeLocalContext::with_contexts(ResolverOutputContext::new(error_reporter, missing_field_errors_enabled)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductWiringFactoryTest_ReportedError {
    pub exception: KotlinError,
    pub message: String,
    pub metadata: Metadata,
}

impl ViaductWiringFactoryTest_ReportedError {
    pub fn new(exception: KotlinError, message: String, metadata: Metadata) -> Self {
        Self { exception, message, metadata }
    }
}

pub struct ViaductWiringFactoryTest_Companion {
    pub result_type: GraphQLObjectType,
}

impl ViaductWiringFactoryTest_Companion {
    pub fn new() -> Self {
        Self { result_type: todo!("translate CallExpression at Kotlin line 392") }
    }
}
