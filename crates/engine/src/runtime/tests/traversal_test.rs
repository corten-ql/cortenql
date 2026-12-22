// Ported from LocalContextFeatureTest.kt, ViaductFieldResolutionFatalExceptionTest.kt,
// ListItemCompletionOverlapTest.kt and NestedTraversalSchedulingTest.kt. A local context always has the
// right type in Rust, and there are no coroutine launches to count.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql_errors::throwable::Throwable;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, later, value, Fetched, Setup};
use crate::api::engine_value::EngineValue;
use crate::deferred::deferred::CompletableDeferred;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation, Observer};
use crate::runtime::resolvers::data_fetcher::{DataFetcherResult, DataFetchingEnvironment};
use crate::runtime::value::{Outcome, Value};

struct Place(&'static str);

/// An empty object, with a context for the fields below it.
fn at(place: &'static str) -> impl Fn(&Arc<DataFetchingEnvironment>) -> Fetched + Send + Sync {
    move |environment| {
        let local_context = Some(environment.parameters.local_context.with::<Place>(Place(place)));
        Ok(Value::Ready(DataFetcherResult { data: json!({}).into(), local_context, ..Default::default() }.into()))
    }
}
fn place(environment: &Arc<DataFetchingEnvironment>) -> Fetched {
    value(json!(environment.parameters.local_context.find::<Place>()?.0))
}

#[tokio::test]
async fn fields_get_the_context_of_the_object_around() {
    let setup = Setup::new("type Query { a: Foo b: Foo } type Foo { x: String }")
        .fetch("Query.a", at("a"))
        .fetch("Query.b", at("b"))
        .fetch("Foo.x", place);
    assert_eq!(json!({ "a": { "x": "a" }, "b": { "x": "b" } }), setup.data("{ a { x } b { x } }").await);

    // The fields of a parent get the context that it has itself.
    let sdl = "directive @parent on FIELD_DEFINITION type Query { company: Company }
        type Company { place: String user: User } type User { place: String parent: Company @parent }";
    let setup = Setup::new(sdl)
        .fetch("Query.company", at("company"))
        .fetch("Company.user", at("user"))
        .fetch("Company.place", place)
        .fetch("User.place", place);
    let expected = json!({ "company": { "user": { "place": "user", "parent": { "place": "company" } } } });
    assert_eq!(expected, setup.data("{ company { user { place parent { place } } } }").await);
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Begin,
    Dispatched,
    Completed,
    /// Completed with a failure.
    Failed,
}
/// Fails at a step of the field or object at the path.
#[derive(Clone, Copy)]
struct Failing {
    of_objects: bool,
    path: &'static str,
    step: Step,
}
impl Failing {
    fn fail_at(&self, step: Step) -> Outcome<()> {
        if self.step == step {
            Err(error("explosion"))
        } else {
            Ok(())
        }
    }
    fn begin<T>(self, of_objects: bool, parameters: &ExecutionParameters) -> Outcome<Observation<T>> {
        if of_objects != self.of_objects || parameters.path().to_string() != self.path {
            return Ok(None);
        }
        self.fail_at(Step::Begin)?;
        Ok(Some(Arc::new(self)))
    }
}
impl<T> Observer<T> for Failing {
    fn on_dispatched(&self) -> Outcome<()> {
        self.fail_at(Step::Dispatched)
    }
    fn on_completed(&self, result: Result<&T, &Throwable>) -> Outcome<()> {
        self.fail_at(if result.is_ok() { Step::Completed } else { Step::Failed })
    }
}
impl Instrumentation for Failing {
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.begin(false, parameters)
    }
    fn begin_fetch_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        self.begin(true, parameters)
    }
}

/// Failures of fetchers belong to their fields, but those of the engine and its instrumentation fail
/// the request.
#[tokio::test]
async fn failures_of_instrumentation_fail_the_request() {
    let field = |path, step| Failing { of_objects: false, path, step };
    let object = |path, step| Failing { of_objects: true, path, step };
    let cases = [
        field("/hello", Step::Begin),
        field("/one/leaf", Step::Begin),
        field("/one/two/leaf", Step::Begin),
        field("/hello", Step::Dispatched),
        field("/hello", Step::Completed),
        field("/broken", Step::Failed),
        object("", Step::Dispatched),
        object("", Step::Completed),
        object("/one/two", Step::Completed),
    ];
    for case in cases {
        let sdl = "type Query { hello: String broken: String one: One }
            type One { leaf: String two: Two } type Two { leaf: String }";
        let mut setup = Setup::new(sdl)
            .fetch_value("Query.hello", json!("world"))
            .fetch("Query.broken", |_| Err(error("broken")))
            .fetch_value("Query.one", json!({ "leaf": "x" }))
            .fetch("One.two", |environment| {
                // Not there yet when the object around it is traversed.
                let two = environment.parameters.scope().start_deferred(async {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                    Ok(EngineValue::from(json!({ "leaf": "y" })))
                });
                later(two)
            });
        setup.instrumentation = Arc::new(case);
        let failure = setup.try_run("{ hello broken one { leaf two { leaf } } }").await.unwrap_err();
        assert!(format!("{failure:?}").contains("explosion"), "{}: {failure:?}", case.path);
    }
}

#[derive(Default)]
struct Completions(Mutex<Vec<String>>);
impl Instrumentation for Arc<Completions> {
    fn begin_field_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(Some(Arc::new(Completion(self.clone(), parameters.path().to_string()))))
    }
}
struct Completion(Arc<Completions>, String);
impl Observer<JsonValue> for Completion {
    fn on_completed(&self, _: Result<&JsonValue, &Throwable>) -> Outcome<()> {
        self.0 .0.lock().unwrap().push(self.1.clone());
        Ok(())
    }
}

#[tokio::test]
async fn items_of_a_list_do_not_wait_for_each_other() {
    let children = Arc::new([(); 2].map(|()| CompletableDeferred::<EngineValue>::new(None)));
    let completions = Arc::<Completions>::default();
    let pending = children.clone();
    let sdl = "type Query { items: [Item] } type Item { id: Int child: Child } type Child { value: Int }";
    let mut setup = Setup::new(sdl).fetch_value("Query.items", json!([{ "id": 0 }, { "id": 1 }])).fetch(
        "Item.child",
        move |environment| {
            let path = environment.parameters.path().to_string();
            later(pending[usize::from(path.contains("[1]"))].deferred().clone())
        },
    );
    setup.instrumentation = Arc::new(completions.clone());
    let execution = setup.start("{ items { child { value } } }");

    children[0].complete(json!({ "value": 10 }).into());
    let is_done = async {
        while !completions.0.lock().unwrap().iter().any(|path| path == "/items[0]/child/value") {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), is_done).await.expect("the first item waits for the second");
    assert!(!execution.is_finished());
    children[1].complete(json!({ "value": 11 }).into());
    let result = execution.await.unwrap().unwrap();
    let expected = json!({ "items": [{ "child": { "value": 10 } }, { "child": { "value": 11 } }] });
    assert_eq!(expected, data(&result));
}
