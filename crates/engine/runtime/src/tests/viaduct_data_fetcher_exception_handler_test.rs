// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ViaductDataFetcherExceptionHandlerTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_fetching_exception::FieldFetchingException;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;

// Kotlin line 29
pub struct ViaductDataFetcherExceptionHandlerTest {
    pub exception_handler: ViaductDataFetcherExceptionHandler,
    pub reporter: ErrorReporter,
    pub captured_throwables: Inferred,
    pub captured_metadata: Inferred,
}

impl ViaductDataFetcherExceptionHandlerTest {
    pub fn new() -> Self {
        Self { exception_handler: todo!("derive property at Kotlin line 30"), reporter: todo!("derive property at Kotlin line 31"), captured_throwables: vec![], captured_metadata: vec![] }
    }

    pub fn set_up(&self) {
        self.reporter = todo!("translate CallExpression at Kotlin line 38");
        self.exception_handler = ViaductDataFetcherExceptionHandler::new(self.reporter, ResolverErrorBuilder::noop);
        self.captured_throwables.clear();
        self.captured_metadata.clear();
    }

    pub fn handle_exception(&self) {
        let throwable = RuntimeException::new("message".to_owned());
        let dfe = todo!("translate CallExpression at Kotlin line 51");
        let params = DataFetcherExceptionHandlerParameters::new_exception_parameters()::exception(throwable)::data_fetching_environment(dfe)::build();
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, result.errors.len());
        assert_eq!("message".to_owned(), self.captured_throwables.first().message);
        assert_eq!(result.errors[0].extensions["fieldName".to_owned()], self.captured_metadata[0].field_name);
        assert_eq!(result.errors[0].extensions["operationName".to_owned()], self.captured_metadata[0].operation_name);
    }

    pub fn handle_exception_with_metadata(&self) {
        let throwable = RuntimeException::new("message".to_owned());
        let params = mock_params_with_directives(throwable);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, result.errors.len());
        assert_eq!("message".to_owned(), self.captured_throwables.first().message);
        let extensions = result.errors[0].extensions;
        assert!(extensions.contains_key("fieldName".to_owned()));
        assert!(extensions.contains_key("parentType".to_owned()));
        assert_false(extensions.contains_key("isFrameworkError".to_owned()));
        assert!(extensions.contains_key("fullyQualifiedErrorClass".to_owned()));
        let metadata = self.captured_metadata.first();
        assert_eq!("fieldName".to_owned(), metadata.field_name);
        assert_eq!("String".to_owned(), metadata.parent_type);
        assert_eq!("operationName".to_owned(), metadata.operation_name);
        assert_eq!(result.errors[0].extensions["fieldName".to_owned()], self.captured_metadata[0].field_name);
        assert_eq!(result.errors[0].extensions["operationName".to_owned()], self.captured_metadata[0].operation_name);
    }

    pub fn handle_exception_with_metadata_null_exception_message(&self) {
        let throwable = RuntimeException::new();
        let params = mock_params_with_directives(throwable);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, result.errors.len());
        assert_null(self.captured_throwables.first().message);
        let extensions = result.errors[0].extensions;
        assert!(extensions.contains_key("fieldName".to_owned()));
        assert!(extensions.contains_key("parentType".to_owned()));
        assert_false(extensions.contains_key("isFrameworkError".to_owned()));
        assert!(extensions.contains_key("fullyQualifiedErrorClass".to_owned()));
        let metadata = self.captured_metadata.first();
        assert_eq!("fieldName".to_owned(), metadata.field_name);
        assert_eq!("String".to_owned(), metadata.parent_type);
        assert_eq!("operationName".to_owned(), metadata.operation_name);
        assert_eq!(result.errors[0].extensions["fieldName".to_owned()], self.captured_metadata[0].field_name);
        assert_eq!(result.errors[0].extensions["operationName".to_owned()], self.captured_metadata[0].operation_name);
    }

    pub fn handle_field_fetching_exception(&self) {
        let cause = RuntimeException::new("TEST MESSAGE".to_owned());
        let err = FieldFetchingException::wrap_with_path_and_location(cause, ResultPath::root_path(), SourceLocation::empty);
        let params = mock_params_with_directives(err);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, result.errors.len());
        todo!("translate BinaryExpression at Kotlin line 144");
        assert_eq!(result.errors[0].extensions["fieldName".to_owned()], self.captured_metadata[0].field_name);
        assert_eq!(result.errors[0].extensions["operationName".to_owned()], self.captured_metadata[0].operation_name);
        assert_eq!(cause, self.captured_throwables.first());
    }

    pub fn handle_tenant_resolver_exception(&self) {
        let inner = todo!("translate CallExpression at Kotlin line 154");
        let throwable = todo!("translate CallExpression at Kotlin line 159");
        let params = mock_params_with_directives(throwable);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, result.errors.len());
        assert_eq!("java.lang.RuntimeException: foo".to_owned(), result.errors.first().message);
        assert_eq!(vec!["Starship.pilot".to_owned(), "Human.name".to_owned()], self.captured_metadata.first().resolvers);
        assert_eq!(false, self.captured_metadata.first().is_framework_error);
        assert_eq!("false".to_owned(), result.errors.first().extensions["isFrameworkError".to_owned()]);
        assert_eq!(self.captured_metadata[0].field_name, result.errors[0].extensions["fieldName".to_owned()]);
        assert_eq!(self.captured_metadata[0].operation_name, result.errors[0].extensions["operationName".to_owned()]);
    }

    pub fn handle_framework_error(&self) {
        let inner = RuntimeException::new("bar".to_owned());
        let throwable = todo!("translate CallExpression at Kotlin line 183");
        let params = mock_params_with_directives(throwable);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(1, self.captured_throwables.len());
        assert!(todo!("translate IsExpression at Kotlin line 192"));
        assert_eq!(true, self.captured_metadata.first().is_framework_error);
        assert_eq!(1, result.errors.len());
        assert_eq!("viaduct.errors.FrameworkException: foo".to_owned(), result.errors.first().message);
        assert_eq!("true".to_owned(), result.errors.first().extensions["isFrameworkError".to_owned()]);
        assert_eq!(self.captured_metadata[0].field_name, result.errors[0].extensions["fieldName".to_owned()]);
        assert_eq!(self.captured_metadata[0].operation_name, result.errors[0].extensions["operationName".to_owned()]);
        assert!(result.errors.first().extensions.contains_key("fullyQualifiedErrorClass".to_owned()));
    }

    pub fn handle_arbitrary_exception_nesting(&self) {
        let actual_exception = IllegalStateException::new("actual error".to_owned());
        let tenant_resolver_exception = todo!("translate CallExpression at Kotlin line 209");
        let completion_exception = CompletionException::new(tenant_resolver_exception);
        let field_fetching_exception = FieldFetchingException::wrap_with_path_and_location(completion_exception, ResultPath::root_path(), SourceLocation::empty);
        let outer_completion_exception = CompletionException::new(field_fetching_exception);
        let params = mock_params_with_directives(outer_completion_exception);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(actual_exception, self.captured_throwables.first());
        assert_eq!("java.lang.IllegalStateException: actual error".to_owned(), result.errors.first().message);
        assert_eq!("java.lang.IllegalStateException".to_owned(), result.errors.first().extensions["fullyQualifiedErrorClass".to_owned()]);
        assert_null(self.captured_metadata.first().resolvers);
    }

    pub fn handle_field_fetching_exception_wrapping_completion_exception(&self) {
        let actual_exception = RuntimeException::new("deep error".to_owned());
        let completion_exception = CompletionException::new(actual_exception);
        let field_fetching_exception = FieldFetchingException::wrap_with_path_and_location(completion_exception, ResultPath::root_path(), SourceLocation::empty);
        let params = mock_params_with_directives(field_fetching_exception);
        let result = self.exception_handler.handle_exception(params).join();
        assert_eq!(actual_exception, self.captured_throwables.first());
        todo!("translate BinaryExpression at Kotlin line 255");
    }

    pub fn request_context_from_get_context_is_passed_through_to_metadata(&self) {
        let request_context = todo!("translate ObjectLiteralExpression at Kotlin line 260");
        let params = mock_params_with_context(RuntimeException::new("err".to_owned()), request_context);
        self.exception_handler.handle_exception(params).join();
        assert_eq!(request_context, self.captured_metadata.first().request_context);
    }

    pub fn request_context_is_null_when_get_context_returns_null(&self) {
        let params = mock_params_with_directives(RuntimeException::new("err".to_owned()));
        self.exception_handler.handle_exception(params).join();
        assert_null(self.captured_metadata.first().request_context);
    }

    pub fn metadata_contains_all_expected_fields(&self) {
        let request_context = todo!("translate ObjectLiteralExpression at Kotlin line 277");
        let params = mock_params_with_context(RuntimeException::new("err".to_owned()), request_context);
        self.exception_handler.handle_exception(params).join();
        let metadata = self.captured_metadata.first();
        assert_eq!("fieldName".to_owned(), metadata.field_name);
        assert_eq!("String".to_owned(), metadata.parent_type);
        assert_eq!("operationName".to_owned(), metadata.operation_name);
        assert_eq!(request_context, metadata.request_context);
        assert_null(metadata.is_framework_error);
        assert_null(metadata.resolvers);
    }

    fn mock_params_with_context(&self, exception: KotlinError, context: Option<KotlinAny>) -> DataFetcherExceptionHandlerParameters {
        let field_def = todo!("translate CallExpression at Kotlin line 295");
        let dfe = todo!("translate CallExpression at Kotlin line 302");
        return DataFetcherExceptionHandlerParameters::new_exception_parameters()::exception(exception)::data_fetching_environment(dfe)::build();
    }

    fn mock_params_with_directives(&self, exception: KotlinError) -> DataFetcherExceptionHandlerParameters {
        let tenant_directive = build_directive("projectInternal".to_owned(), build_argument("name".to_owned(), "projectName".to_owned()));
        let field_def = todo!("translate CallExpression at Kotlin line 330");
        let dfe = todo!("translate CallExpression at Kotlin line 339");
        return DataFetcherExceptionHandlerParameters::new_exception_parameters()::exception(exception)::data_fetching_environment(dfe)::build();
    }

    fn build_directive(&self, directive_name: String, argument: GraphQLAppliedDirectiveArgument) -> GraphQLAppliedDirective { GraphQLAppliedDirective::new_directive()::name(directive_name)::argument(argument)::build() }

    fn build_argument(&self, name: String, value: String) -> Inferred { GraphQLAppliedDirectiveArgument::new_argument()::type_(Scalars::graph_ql_string)::name(name)::value_programmatic(value)::build() }
}

pub struct ViaductDataFetcherExceptionHandlerTest_Companion {
    pub mock_step_info: Inferred,
    pub mock_field: Inferred,
}

impl ViaductDataFetcherExceptionHandlerTest_Companion {
    pub fn new() -> Self {
        Self { mock_step_info: todo!("translate CallExpression at Kotlin line 384"), mock_field: todo!("translate CallExpression at Kotlin line 388") }
    }
}
