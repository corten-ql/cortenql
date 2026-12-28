// Ported from ViaductDataFetcherExceptionHandlerTest.kt. The exceptions come from a data fetcher, and the
// errors are those of the response.
use std::sync::{Arc, Mutex};

use cortenql_errors::exceptions::{
    ErroneousFieldException, FieldError, FrameworkException, InternalError, PathSegment as ErrorPathSegment,
    ResolverException,
};
use cortenql_errors::throwable::Throwable;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{error, Setup};
use crate::api::error_reporter::{ErrorReporter, Metadata};
use crate::api::exceptions::SubqueryExecutionException;
use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_error::{GraphQLError as BuiltError, PathSegment};
use crate::api::resolver_error_builder::{NoopResolverErrorBuilder, ResolverErrorBuilder};
use crate::api::result_path::ResultPath;
use crate::runtime::exceptions::{FieldFetchingException, InternalEngineException};
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::resolvers::exception_handler::{CortenQLDataFetcherExceptionHandler, DataFetcherExceptionHandler};
use crate::runtime::value::Outcome;

#[derive(Default)]
struct Reports(Mutex<Vec<(Throwable, String, Metadata)>>);
impl ErrorReporter for Reports {
    fn report_resolver_error(&self, exception: &Throwable, message: &str, metadata: &Metadata) {
        self.0.lock().unwrap().push((exception.clone(), message.into(), metadata.clone()));
    }
}

/// Passes on this exception itself. A failure of a data fetcher would be wrapped in a `FieldFetchingException`.
struct Unwrapped(Throwable, CortenQLDataFetcherExceptionHandler);
impl DataFetcherExceptionHandler for Unwrapped {
    fn handle(&self, _: &Throwable, environment: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
        self.1.handle(&self.0, environment)
    }
}

/// The errors of a field that fails, and what was reported.
async fn fail(
    exception: &Throwable,
    error_builder: Arc<dyn ResolverErrorBuilder>,
) -> (Vec<GraphQLError>, Throwable, String, Metadata) {
    let reports = Arc::new(Reports::default());
    let failure = exception.clone();
    let mut setup = Setup::new("type Query { field: String }").fetch("Query.field", move |_| Err(failure.clone()));
    let handler = CortenQLDataFetcherExceptionHandler { error_reporter: reports.clone(), error_builder };
    setup.exception_handler = Arc::new(Unwrapped(exception.clone(), handler));
    let result = setup.run("query Operation { alias: field }").await;
    let mut reports = std::mem::take(&mut *reports.0.lock().unwrap());
    assert_eq!(1, reports.len());
    let (exception, message, metadata) = reports.remove(0);
    (result.errors, exception, message, metadata)
}
fn paths(errors: &[GraphQLError]) -> Vec<String> {
    errors.iter().map(|error| error.path.as_ref().unwrap().to_string()).collect()
}

#[tokio::test]
async fn ordinary_failures() {
    for message in ["message", ""] {
        let exception = error(message);
        let (errors, reported, report, metadata) = fail(&exception, Arc::new(NoopResolverErrorBuilder)).await;
        assert!(exception.same(&reported));
        assert_eq!(format!("{}: {message}", exception.class_name()), errors[0].message);
        assert_eq!((1, ["/alias"]), (errors.len(), [&*paths(&errors)[0]]));
        let expected = json!({
            "fieldName": "field", "parentType": "Query", "operationName": "Operation",
            "fullyQualifiedErrorClass": exception.class_name(),
        });
        assert_eq!(expected, JsonValue::Object(errors[0].extensions.clone().unwrap()));
        assert!(report.starts_with("Error fetching Operation:/alias of type Query.String: "), "{report}");

        let names = (metadata.field_name.as_deref(), metadata.parent_type.as_deref());
        assert_eq!((Some("field"), Some("Query")), names);
        assert_eq!(Some("Operation"), metadata.operation_name.as_deref());
        assert_eq!((None, None), (metadata.is_framework_error, metadata.resolvers));
        assert_eq!(Some(vec![PathSegment::from("alias")]), metadata.execution_path);
        assert!(metadata.request_context.is_none() && metadata.source_location.is_some());
    }
}

/// The message of the panic is only logged, because it can have what the handler was to hide.
#[tokio::test]
async fn a_handler_that_panics() {
    struct Panics;
    impl DataFetcherExceptionHandler for Panics {
        fn handle(&self, _: &Throwable, _: &DataFetchingEnvironment) -> Outcome<Vec<GraphQLError>> {
            panic!("secret")
        }
    }
    let mut setup = Setup::new("type Query { field: String }").fetch("Query.field", |_| Err(error("hidden")));
    setup.exception_handler = Arc::new(Panics);
    let errors = setup.run("{ field }").await.errors;
    let messages: Vec<_> = errors.iter().map(|error| &*error.message).collect();
    assert_eq!(["Exception while fetching data (/field) : The exception handler panicked"], messages[..]);
}

/// Upstream mocks the exceptions, and so the text of the class names differs.
#[tokio::test]
async fn failures_of_resolvers_and_of_the_framework() {
    let actual = error("foo");
    let inner = ResolverException::new(actual.clone(), "Human.name").into();
    let outer = ResolverException::new(inner, "Starship.pilot").into();
    let (errors, reported, _, metadata) = fail(&outer, Arc::new(NoopResolverErrorBuilder)).await;
    assert!(actual.same(&reported));
    assert_eq!(format!("{}: foo", actual.class_name()), errors[0].message);
    assert_eq!(Some(vec!["Starship.pilot".into(), "Human.name".into()]), metadata.resolvers);
    assert_eq!(Some(false), metadata.is_framework_error);
    let extensions = errors[0].extensions.as_ref().unwrap();
    assert_eq!(("false", "Starship.pilot > Human.name"), {
        (extensions["isFrameworkError"].as_str().unwrap(), extensions["resolvers"].as_str().unwrap())
    });

    // What caused a failure of the framework is not its own message.
    let framework: Throwable = FrameworkException::new("foo", Some(error("bar"))).into();
    let (errors, reported, _, metadata) = fail(&framework, Arc::new(NoopResolverErrorBuilder)).await;
    assert!(framework.same(&reported));
    assert_eq!(format!("{}: foo", framework.class_name()), errors[0].message);
    assert_eq!(Some(true), metadata.is_framework_error);
    assert_eq!("true", errors[0].extensions.as_ref().unwrap()["isFrameworkError"]);
}

/// The client must not see how the engine works, wherever the failure comes from.
#[tokio::test]
async fn mistakes_of_the_engine_do_not_tell_the_client_what_happened() {
    let internal: Throwable = InternalError::new("secret").into();
    let place = || ResultPath::root().segment("field");
    for exception in [
        internal.clone(),
        ResolverException::new(internal.clone(), "Test.field").into(),
        FieldFetchingException::wrap(internal.clone(), place(), None),
        InternalEngineException::wrap(internal.clone(), place(), None),
        FrameworkException::new(format!("Reading failed: {internal}"), Some(internal.clone())).into(),
        SubqueryExecutionException::field_resolution_failed(internal.clone()).into(),
    ] {
        let (errors, ..) = fail(&exception, Arc::new(NoopResolverErrorBuilder)).await;
        let response = format!("{:?}", errors.iter().map(GraphQLError::to_specification).collect::<Vec<_>>());
        assert!(response.contains("Internal error") && !response.contains("secret"), "{response}");
    }
    let (errors, reported, _, metadata) = fail(&internal, Arc::new(NoopResolverErrorBuilder)).await;
    assert_eq!(("Internal error", Some(true)), (&*errors[0].message, metadata.is_framework_error));
    // The error reporter can see it.
    assert_eq!("secret", reported.downcast_ref::<InternalError>().unwrap().detail());
}

#[tokio::test]
async fn nested_failures() {
    let actual = error("actual");
    let resolver = ResolverException::new(actual.clone(), "Test.field").into();
    let place = || ResultPath::root().segment("elsewhere");
    let fetching = FieldFetchingException::wrap(resolver, place(), None);
    let (errors, reported, _, metadata) = fail(&fetching, Arc::new(NoopResolverErrorBuilder)).await;
    assert!(actual.same(&reported));
    assert_eq!(format!("{}: actual", actual.class_name()), errors[0].message);
    // The outermost exception does not say which resolvers were involved.
    assert_eq!(None, metadata.resolvers);
}

/// The errors of a field that a resolver has read stay as they are.
#[tokio::test]
async fn errors_of_other_fields() {
    let path = vec![ErrorPathSegment::Key("list".into()), ErrorPathSegment::Index(1)];
    let extensions = json!({ "code": 1 }).as_object().unwrap().clone();
    let located = FieldError { path: Some(path), extensions: extensions.clone(), ..FieldError::new("located") };
    let exception = ErroneousFieldException::new(vec![located, FieldError::new("plain")]).into();
    let (errors, ..) = fail(&exception, Arc::new(NoopResolverErrorBuilder)).await;
    // The response has them in the order of their paths.
    assert_eq!(["plain", "located"], [&*errors[0].message, &*errors[1].message]);
    assert_eq!(["/alias", "/list[1]"], paths(&errors)[..]);
    assert_eq!(Some(extensions), errors[1].extensions);

    let (errors, ..) = fail(&ErroneousFieldException::new(Vec::new()).into(), Arc::new(NoopResolverErrorBuilder)).await;
    assert_eq!("ErroneousFieldException: The field failed without saying why", errors[0].message);
}

#[tokio::test]
async fn built_errors() {
    /// Gives these errors for failures with the message `known`.
    struct Builder(Vec<BuiltError>);
    impl ResolverErrorBuilder for Builder {
        fn exception_to_graph_ql_error(&self, exception: &Throwable, metadata: &Metadata) -> Option<Vec<BuiltError>> {
            assert_eq!(Some("field"), metadata.field_name.as_deref());
            (exception.to_string().contains("known")).then(|| self.0.clone())
        }
    }
    let own_path = BuiltError { path: Some(vec!["x".into(), 2.into()]), ..BuiltError::new("one") };
    let builder = || Arc::new(Builder(vec![own_path.clone(), BuiltError::new("two")]));
    let (errors, reported, ..) = fail(&error("known"), builder()).await;
    assert_eq!(["two", "one"], [&*errors[0].message, &*errors[1].message]);
    assert_eq!(["/alias", "/x[2]"], paths(&errors)[..]);
    assert!(reported.to_string().contains("known"));

    let (errors, ..) = fail(&error("other"), builder()).await;
    assert!(errors.len() == 1 && errors[0].message.ends_with("other"));
}

/// Ported from FieldFetchingExceptionTest.kt and InternalEngineExceptionTest.kt.
#[test]
fn exceptions_are_not_wrapped_twice() {
    let place = || ResultPath::root().segment("a");
    let is_mistake = |exception: Throwable| exception.is::<InternalError>();
    let fetching = FieldFetchingException::wrap(error("x"), place(), None);
    assert!(fetching.is::<FieldFetchingException>() && fetching.is_passthrough());
    let twice = FieldFetchingException::wrap(fetching.clone(), place(), None);
    assert!(twice.throwable_cause().is_some_and(|cause| !cause.is::<FieldFetchingException>()));
    // Another field can fail because of this one.
    assert!(FieldFetchingException::wrap(fetching, ResultPath::root(), None).is::<FieldFetchingException>());

    let internal = InternalEngineException::wrap(error("x"), place(), None);
    assert!(internal.is::<InternalEngineException>());
    assert!(is_mistake(InternalEngineException::wrap(internal, ResultPath::root(), None)));
}
