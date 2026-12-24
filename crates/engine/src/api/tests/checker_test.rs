use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::json;

use super::{map, schema};
use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, CheckerType, NoOpCheckerExecutorFactory};
use crate::api::checker_metadata::CheckerMetadata;
use crate::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_selection_set::FieldDirectives;
use crate::api::JsonMap;

struct TestExecutor;
impl CheckerExecutor for TestExecutor {
    fn execute<'a>(
        &'a self,
        _: &'a JsonMap,
        _: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        _: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>> {
        ready(Ok(CheckerResult::Success)).boxed()
    }
}
#[test]
fn executors_require_no_selections_by_default() {
    assert!(TestExecutor.required_selection_sets().is_empty());
    assert!(TestExecutor.checker_metadata().is_none());
}
#[test]
fn no_op_factory_has_no_checkers() {
    let schema = schema("extend type Query { x: Int }");
    let factory = NoOpCheckerExecutorFactory;
    assert!(factory.checker_executor_for_field(&schema, "Query", "x").unwrap().is_none());
    assert!(factory.checker_executor_for_type(&schema, "Query").unwrap().is_none());
}

#[test]
fn metadata_tags() {
    let mut metadata = CheckerMetadata {
        checker_name: "Permissions".into(),
        type_name: "User".into(),
        field_name: Some("email".into()),
    };
    assert_eq!("Permissions:User.email", metadata.to_tag_string());
    metadata.field_name = None;
    assert_eq!("Permissions:User", metadata.to_tag_string());
}

struct TestDirectives;
impl FieldDirectives for TestDirectives {
    fn has_directive(&self, name: &str, args: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable> {
        Ok(name == "testDirective" && args.is_none_or(|args| args(&map(json!({ "enabled": true })))))
    }
}
#[test]
fn context_has_the_directives() {
    assert!(CheckerResultContext::default().field_directives.is_none());
    let context = CheckerResultContext { field_directives: Some(Arc::new(TestDirectives)) };
    let directives = context.field_directives.unwrap();
    assert!(directives.has_directive("testDirective", None).unwrap());
    assert!(directives.has_directive("testDirective", Some(&|args| args["enabled"] == true)).unwrap());
    assert!(!directives.has_directive("testDirective", Some(&|args| args["enabled"] == false)).unwrap());
    assert!(!directives.has_directive("unknownDirective", None).unwrap());
}

struct TestError(Throwable);
impl CheckerError for TestError {
    fn error(&self) -> Throwable {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        field_result
    }
}
#[test]
fn results() {
    let new = |message: &str| {
        let error = Throwable::from(IllegalStateException(message.into()));
        (CheckerResult::Error(Arc::new(TestError(error.clone()))), error)
    };
    let error_of = |result: CheckerResult| result.as_error().map(|error| error.error());
    let success = CheckerResult::Success;
    let (first, first_error) = new("first");
    let (second, second_error) = new("second");

    assert!(success.as_error().is_none());
    assert!(first.as_error().unwrap().is_error_for_resolver(&CheckerResultContext::default()));
    assert_eq!(None, error_of(success.combine(&success)));
    assert_eq!(Some(first_error.clone()), error_of(success.combine(&first)));
    assert_eq!(Some(first_error.clone()), error_of(first.combine(&success)));
    // The error decides, and this one prefers the result for the field.
    assert_eq!(Some(second_error), error_of(first.combine(&second)));
    assert_eq!(Some(first_error), error_of(second.combine(&first)));
}
