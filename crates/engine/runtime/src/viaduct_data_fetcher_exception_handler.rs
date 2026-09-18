// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ViaductDataFetcherExceptionHandler.kt
use std::collections::{HashMap, HashSet};
use crate::field_fetching_exception::FieldFetchingException;
use vd_shared_errors::exceptions::ErroneousFieldException;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_shared_utils::logger_property::logger;

// Kotlin line 21
pub struct ViaductDataFetcherExceptionHandler {
    pub error_reporter: ErrorReporter,
    pub error_builder: ResolverErrorBuilder,
}

impl ViaductDataFetcherExceptionHandler {
    pub fn new(error_reporter: ErrorReporter, error_builder: ResolverErrorBuilder) -> Self {
        Self { error_reporter, error_builder }
    }

    pub fn handle_exception(&self, handler_parameters: DataFetcherExceptionHandlerParameters) -> CompletableFuture<DataFetcherExceptionHandlerResult> {
        log.debug("Handling exception for field: {}".to_owned(), handler_parameters.data_fetching_environment.field_definition.name, handler_parameters.exception);
        let errors = process_exception(handler_parameters);
        log.debug("Processed exception for field: {} with error: {}".to_owned(), handler_parameters.data_fetching_environment.field_definition.name, errors);
        return CompletableFuture::completed_future(DataFetcherExceptionHandlerResult::new_result()::errors(errors)::build());
    }

    fn process_exception(&self, params: DataFetcherExceptionHandlerParameters) -> Vec<GraphQLError> {
        let exception_for_metadata = UnwrapExceptionUtil::unwrap_exception(params.exception, todo!("translate CallableReferenceExpression at Kotlin line 53"));
        let unwrapped_exception = UnwrapExceptionUtil::unwrap_exception_for_error(params.exception);
        let env = params.data_fetching_environment;
        let operation_name: Option<String> = env.operation_definition.name;
        let metadata = get_metadata(params, operation_name, exception_for_metadata);
        let errors = get_errors(unwrapped_exception, env, metadata);
        let message: String = get_error_message(operation_name, env, metadata);
        self.error_reporter.report_resolver_error(unwrapped_exception, message, metadata);
        return errors;
    }

    pub fn get_metadata(&self, params: DataFetcherExceptionHandlerParameters, operation_name: Option<String>, exception: KotlinError) -> Metadata {
        if params.field_definition == None { return ErrorReporter::metadata::empty };
        let is_framework_error = todo!("translate WhenExpression at Kotlin line 83");
        let field_name = todo!("translate SafeQualifiedExpression at Kotlin line 90");
        let parent_type = todo!("translate SafeQualifiedExpression at Kotlin line 91");
        let env = params.data_fetching_environment;
        let graphql_source_location = todo!("translate SafeQualifiedExpression at Kotlin line 94");
        let request_context = env.get_context();
        return ErrorReporter::Metadata::new(field_name, parent_type, operation_name, is_framework_error, todo!("translate SafeQualifiedExpression at Kotlin line 102"), env.execution_step_info.path.to_list(), todo!("translate SafeQualifiedExpression at Kotlin line 104"), request_context);
    }

    fn get_errors(&self, exception: KotlinError, env: DataFetchingEnvironment, metadata: Metadata) -> Vec<GraphQLError> {
        let viaduct_errors = self.error_builder.exception_to_graph_ql_error(exception, metadata);
        let errors = todo!("translate SafeQualifiedExpression at Kotlin line 119");
        return errors.unwrap_or_else(|| todo!("translate WhenExpression at Kotlin line 130"));
    }

    fn get_error_message(&self, operation_name: Option<String>, env: DataFetchingEnvironment, metadata: Metadata) -> String {
        return "Error fetching %s:%s of type %s.%s: %s".to_owned().format(operation_name, env.execution_step_info.path, todo!("translate SafeQualifiedExpression at Kotlin line 162"), todo!("translate SafeQualifiedExpression at Kotlin line 163"), metadata);
    }

    fn resolver_call_chain(&self, exception: TenantResolverException) -> Vec<String> {
        return todo!("translate CallExpression at Kotlin line 169").todo!("translate CallExpression at Kotlin line 170").to_list();
    }
}

pub struct ViaductDataFetcherExceptionHandler_Companion {
    extension_error_types_override: HashMap<Class<KotlinAny>, String>,
    log: Inferred,
}

impl ViaductDataFetcherExceptionHandler_Companion {
    pub fn new() -> Self {
        Self { extension_error_types_override: map_of(todo!("translate BinaryExpression at Kotlin line 26")), log: todo!("derive property at Kotlin line 27") }
    }
}
