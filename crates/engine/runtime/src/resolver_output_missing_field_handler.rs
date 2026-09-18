// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ResolverOutputMissingFieldHandler.kt
use std::collections::{HashMap, HashSet};
use crate::resolver_output_context::ResolverOutputContext;
use crate::resolver_output_context::ResolverOutputMissingFieldException;
use vd_service_api::error_reporter::ErrorReporter;
use vd_shared_utils::logger_property::logger;

// Kotlin line 11
pub struct ResolverOutputMissingFieldHandler {
    log: Inferred,
}

impl ResolverOutputMissingFieldHandler {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 63") }
    }

    pub fn report_missing_field(&self, environment: DataFetchingEnvironment, object_type: String, field_name: String, output_context: ResolverOutputContext) -> Option<DataFetcherResult<Option<KotlinAny>>> {
        let exception = ResolverOutputMissingFieldException::new(object_type, field_name);
        let message = check_not_null(exception.message);
        todo!("translate TryExpression at Kotlin line 25");
        return if output_context.missing_field_errors_enabled {
            DataFetcherResult::new_result()::error(GraphqlErrorBuilder::new_error(environment)::message(message)::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 51")))::build())::build();
        } else {
            None;
        };
    }
}
