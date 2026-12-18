//! Turns the failures of fields into errors for the client.
use std::sync::Arc;

use viaduct_errors::exceptions::{ErroneousFieldException, FrameworkException, TenantResolverException};
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::source_location::SourceLocation;

use crate::api::error_reporter::{ErrorReporter, Metadata};
use crate::api::exceptions::TenantModuleException;
use crate::api::graph_ql_error::GraphQLError;
use crate::api::resolver_error::PathSegment;
use crate::api::resolver_error_builder::ResolverErrorBuilder;
use crate::api::result_path::ResultPath;
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::runtime::exceptions::{unwrap_concurrency_wrappers, unwrap_exception_for_error, FieldFetchingException};
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;

/// graphql-java: `DataFetcherExceptionHandler`.
pub trait DataFetcherExceptionHandler: Send + Sync {
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>>;
}

/// Used if another handler fails.
pub struct SimpleDataFetcherExceptionHandler;
impl DataFetcherExceptionHandler for SimpleDataFetcherExceptionHandler {
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
        let exception = unwrap_concurrency_wrappers(exception);
        let path = environment.path();
        Ok(vec![environment.error(format!("Exception while fetching data ({path}) : {}", &**exception))])
    }
}

/// Reports every failure, and lets the error builder decide what the client sees.
pub struct ViaductDataFetcherExceptionHandler {
    pub error_reporter: Arc<dyn ErrorReporter>,
    pub error_builder: Arc<dyn ResolverErrorBuilder>,
}
impl DataFetcherExceptionHandler for ViaductDataFetcherExceptionHandler {
    fn handle(&self, exception: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
        // The outer exceptions say where the failure comes from, the innermost what it is.
        let metadata = metadata(unwrap_concurrency_wrappers(exception), environment);
        let exception = unwrap_exception_for_error(exception);
        let errors = self.errors(exception, environment, &metadata);
        let message = error_message(environment, &metadata);
        self.error_reporter.report_resolver_error(exception, &message, &metadata);
        Ok(errors)
    }
}
impl ViaductDataFetcherExceptionHandler {
    fn errors(
        &self,
        exception: &Throwable,
        environment: &DataFetchingEnvironment,
        metadata: &Metadata,
    ) -> Vec<GraphQLError> {
        let path_or_own = |path: Option<Vec<PathSegment>>| {
            let path = path.map(|path| path.into_iter().fold(ResultPath::root(), |path, next| path.segment(next)));
            Some(path.unwrap_or_else(|| environment.path().clone()))
        };
        if let Some(errors) = self.error_builder.exception_to_graph_ql_error(exception, metadata) {
            let to_engine_error = |error: crate::api::resolver_error::GraphQLError| GraphQLError {
                path: path_or_own(error.path),
                locations: Some(error.locations.unwrap_or_default()),
                extensions: Some(error.extensions),
                ..GraphQLError::new(error.message)
            };
            return errors.into_iter().map(to_engine_error).collect();
        }
        if let Some(fetching) = exception.downcast_ref::<FieldFetchingException>() {
            return vec![fetching.to_graph_ql_error()];
        }
        if let Some(erroneous) = exception.downcast_ref::<ErroneousFieldException>() {
            let errors = erroneous.field_errors.iter();
            let to_engine_error = |error: &viaduct_errors::exceptions::FieldError| GraphQLError {
                path: path_or_own(error.path.as_ref().map(|path| path.iter().map(to_segment).collect())),
                extensions: Some(error.extensions.clone()),
                ..environment.error(&error.message)
            };
            return errors.map(to_engine_error).collect();
        }
        let class_name = exception.class_name();
        let mut extensions: JsonMap = metadata.to_extensions();
        extensions.insert("fullyQualifiedErrorClass".into(), class_name.into());
        let message = format!("{class_name}: {}", &**exception);
        vec![GraphQLError { extensions: Some(extensions), ..environment.error(message) }]
    }
}

fn to_segment(segment: &viaduct_errors::exceptions::PathSegment) -> PathSegment {
    match segment {
        viaduct_errors::exceptions::PathSegment::Key(key) => PathSegment::Key(key.clone()),
        viaduct_errors::exceptions::PathSegment::Index(index) => PathSegment::Index(*index),
    }
}

fn metadata(exception: &Throwable, environment: &DataFetchingEnvironment) -> Metadata {
    let resolver_failure = exception.downcast_ref::<TenantResolverException>();
    let is_framework_error = if exception.is::<FrameworkException>() {
        Some(true)
    } else if resolver_failure.is_some() || exception.is_tenant() || exception.is::<TenantModuleException>() {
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
        resolvers: resolver_failure.map(TenantResolverException::resolvers),
        execution_path: Some(environment.path().to_vec()),
        source_location: definition
            .location()
            .and_then(|span| SourceLocation::from_span(span, &parameters.schema().schema().sources)),
        request_context: parameters.request.request_context.clone(),
        ..Metadata::default()
    }
}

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
