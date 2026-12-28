//! Turns the failures of fields into errors for the client.
//!
//! Field completion calls the [`DataFetcherExceptionHandler`] of the engine when the value of a field is a
//! failure. The handler returns the errors that the response gets for the field.
//! [`CortenQLDataFetcherExceptionHandler`] is the normal one, and [`SimpleDataFetcherExceptionHandler`] is the
//! fallback for when a handler fails itself.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use cortenql_errors::exceptions::{
    is_module_error, ErroneousFieldException, FrameworkException, InternalError, ResolverException,
};
use cortenql_errors::throwable::{PanicException, Throwable};
use cortenql_graphql::source_location::SourceLocation;

use crate::api::error_reporter::{ErrorReporter, Metadata};
use crate::api::exceptions::ModuleException;
use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_error::PathSegment;
use crate::api::resolver_error_builder::ResolverErrorBuilder;
use crate::api::result_path::ResultPath;
use crate::runtime::exceptions::{
    message_for_client, unwrap_concurrency_wrappers, unwrap_exception_for_error, FieldFetchingException,
};
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::value::Outcome;

/// graphql-java: `DataFetcherExceptionHandler`.
pub trait DataFetcherExceptionHandler: Send + Sync {
    /// The errors that the response gets for `exception` at the field of `environment`. `Err` if the handler fails.
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>>;
}

/// Makes one error with the message of the failure, at the path and location of the field.
///
/// Used if another handler fails.
pub struct SimpleDataFetcherExceptionHandler;
impl DataFetcherExceptionHandler for SimpleDataFetcherExceptionHandler {
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
        let exception = unwrap_concurrency_wrappers(exception);
        let path = environment.path();
        Ok(vec![environment.error(format!(
            "Exception while fetching data ({path}) : {}",
            message_for_client(exception, environment.path(), &environment.parameters)
        ))])
    }
}

/// Reports every failure, and lets the error builder decide what the client sees.
pub struct CortenQLDataFetcherExceptionHandler {
    /// Gets every failure, with metadata about the field and the operation.
    pub error_reporter: Arc<dyn ErrorReporter>,
    /// May turn a failure into errors of its own. If it returns `None`, the defaults below apply.
    pub error_builder: Arc<dyn ResolverErrorBuilder>,
}
impl DataFetcherExceptionHandler for CortenQLDataFetcherExceptionHandler {
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
        // The outer exceptions say where the failure comes from, the innermost what it is.
        let metadata = metadata(unwrap_concurrency_wrappers(exception), environment);
        let exception = unwrap_exception_for_error(exception);
        let errors = self.errors(exception, environment, &metadata);
        let message = error_message(environment, &metadata);
        report(&*self.error_reporter, exception, &message, &metadata);
        Ok(errors)
    }
}
/// Runs code of the application that handles an error. If it panics, the panic is logged, and the result is an error
/// that only names `what`. The client can see that error, but the panic can have the message that the code was to hide.
pub(crate) fn guard_error_handling<T>(what: &str, block: impl FnOnce() -> T) -> Outcome<T> {
    catch_unwind(AssertUnwindSafe(block)).map_err(|payload| {
        log::error!("{what} panicked: {}", PanicException::from_payload(payload));
        Throwable::message(format!("{what} panicked"))
    })
}

/// Reports a failure. A panic of the reporter is only logged, because the response does not depend on it.
pub(crate) fn report(reporter: &dyn ErrorReporter, failure: &Throwable, message: &str, metadata: &Metadata) {
    let report = || reporter.report_resolver_error(failure, message, metadata);
    // The guard has logged it.
    let _ = guard_error_handling("The error reporter", report);
}

impl CortenQLDataFetcherExceptionHandler {
    /// The errors that the client sees. The first rule that applies wins:
    ///
    /// 1. what the error builder makes of it, with the path of the field where the builder gave none. If the builder
    ///    panics, an error that says so, without the failure that it may have wanted to hide;
    /// 2. the error that a `FieldFetchingException` carries;
    /// 3. one error per field error of an `ErroneousFieldException`, if it has any;
    /// 4. one error with the message if it is for clients, and the metadata as extensions.
    fn errors(
        &self,
        exception: &Throwable,
        environment: &DataFetchingEnvironment,
        metadata: &Metadata,
    ) -> Vec<GraphQLError> {
        let build = || self.error_builder.exception_to_graph_ql_error(exception, metadata);
        let built = match guard_error_handling("The error builder", build) {
            Ok(built) => built,
            Err(panic) => return vec![environment.error(panic.to_string())],
        };
        if let Some(errors) = built {
            return errors.into_iter().map(|error| error_of_builder(error, environment)).collect();
        }
        if let Some(fetching) = exception.downcast_ref::<FieldFetchingException>() {
            return vec![fetching.to_graph_ql_error(&environment.parameters)];
        }
        if let Some(erroneous) = exception.downcast_ref::<ErroneousFieldException>() {
            // Without an error, the client could not tell the failure from a null.
            if !erroneous.field_errors.is_empty() {
                return erroneous.field_errors.iter().map(|error| error_of_field(error, environment)).collect();
            }
        }
        vec![GraphQLError {
            extensions: Some(metadata.to_extensions()),
            ..environment.error(message_for_client(exception, environment.path(), &environment.parameters))
        }]
    }
}

/// An error that the error builder of the application made, for the response.
fn error_of_builder(
    error: crate::api::resolver_error::GraphQLError,
    environment: &DataFetchingEnvironment,
) -> GraphQLError {
    GraphQLError {
        path: Some(path_or_own(error.path, environment)),
        locations: Some(error.locations.unwrap_or_default()),
        extensions: Some(error.extensions),
        ..GraphQLError::new(error.message)
    }
}

/// One of the errors of an `ErroneousFieldException`, for the response.
fn error_of_field(
    error: &cortenql_errors::exceptions::FieldError,
    environment: &DataFetchingEnvironment,
) -> GraphQLError {
    let path = error.path.as_ref().map(|path| path.iter().map(to_segment).collect());
    GraphQLError {
        path: Some(path_or_own(path, environment)),
        extensions: Some(error.extensions.clone()),
        ..environment.error(&error.message)
    }
}

/// The path that an error has itself, or else the one of the field.
fn path_or_own(path: Option<Vec<PathSegment>>, environment: &DataFetchingEnvironment) -> ResultPath {
    let Some(segments) = path else { return environment.path().clone() };
    let mut path = ResultPath::root();
    for segment in segments {
        path = path.segment(segment);
    }
    path
}

/// Converts a path segment of `cortenql_errors` to the one of the engine API.
fn to_segment(segment: &cortenql_errors::exceptions::PathSegment) -> PathSegment {
    match segment {
        cortenql_errors::exceptions::PathSegment::Key(key) => PathSegment::Key(key.clone()),
        cortenql_errors::exceptions::PathSegment::Index(index) => PathSegment::Index(*index),
    }
}

/// Describes the failed field for the reporter and the error builder.
///
/// `is_framework_error` is `Some(true)` for a framework exception, `Some(false)` for a failure of a resolver or a
/// module, and `None` if neither is known.
fn metadata(exception: &Throwable, environment: &DataFetchingEnvironment) -> Metadata {
    let resolver_failure = exception.downcast_ref::<ResolverException>();
    let is_framework_error = if exception.is::<FrameworkException>() || exception.is::<InternalError>() {
        Some(true)
    } else if resolver_failure.is_some() || is_module_error(exception) || exception.is::<ModuleException>() {
        Some(false)
    } else {
        None
    };
    let parameters = &environment.parameters;
    let definition = environment.field_definition();
    Metadata {
        field_name: Some(definition.name.to_string()),
        parent_type: Some(environment.parent_type().name.to_string()),
        operation_name: parameters.constants.operation.operation_name.clone(),
        is_framework_error,
        resolvers: resolver_failure.map(ResolverException::resolvers),
        execution_path: Some(environment.path().to_vec()),
        source_location: definition
            .location()
            .and_then(|span| SourceLocation::from_span(span, &parameters.schema().schema().sources)),
        request_context: parameters.request.request_context.clone(),
        ..Metadata::default()
    }
}

/// The message for the reporter: operation, path, parent type, field type and the metadata.
fn error_message(environment: &DataFetchingEnvironment, metadata: &Metadata) -> String {
    let operation = metadata.operation_name.as_deref().unwrap_or("null");
    let field_type = &environment.field_definition().ty;
    // Only the name of a type without lists and non-null.
    let field_type = match field_type {
        apollo_compiler::ast::Type::Named(name) => name.as_str(),
        _ => "null",
    };
    let parent_type = &environment.parent_type().name;
    format!("Error fetching {operation}:{} of type {parent_type}.{field_type}: {metadata}", environment.path())
}
