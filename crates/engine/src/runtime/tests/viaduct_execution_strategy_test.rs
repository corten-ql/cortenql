//! Not ported: the tests of incremental delivery, and those of how JVM exceptions are wrapped.
use std::future::IntoFuture;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value as JsonValue};
use viaduct_errors::throwable::Throwable;

use super::execution_test_helpers::{data, error, errors, later, value, Setup, TestChecker};
use super::mock_registry::MockRegistry;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::graph_ql_error::GraphQLError;
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::deferred::deferred::{CompletableDeferred, Deferred, Outcome};
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation, Observer};
use crate::runtime::resolvers::data_fetcher::{DataFetcherResult, DataFetchingEnvironment};
use crate::runtime::value::Value;

/// Something that a test waits for, or completes.
fn signal<T: Clone + Send + Sync + 'static>() -> Arc<CompletableDeferred<T>> {
    Arc::new(CompletableDeferred::new(None))
}
fn deferred(signal: &CompletableDeferred<EngineValue>) -> Deferred<EngineValue> {
    signal.deferred().clone()
}
fn json_value(value: JsonValue) -> EngineValue {
    value.into()
}

#[tokio::test]
async fn executes_a_field() {
    let setup = Setup::new("type Query { foo: String }").fetch_value("Query.foo", json!("bar"));
    assert_eq!(json!({"foo": "bar"}), setup.data("{ foo }").await);
}

#[tokio::test]
async fn fields_without_a_fetcher_are_read_from_the_source() {
    let mut setup = Setup::new("type Query { foo: Foo, missing: Int } type Foo { bar: [Int] }");
    setup.root = json!({"foo": {"bar": [1, 2]}});
    let data = setup.data("{ a: foo { bar __typename } missing }").await;
    assert_eq!(json!({"a": {"bar": [1, 2], "__typename": "Foo"}, "missing": null}), data);
}

type BeginCompleteObject = Box<dyn Fn(&ExecutionParameters) + Send + Sync>;
struct CompletionProbe {
    object: BeginCompleteObject,
    field: BeginCompleteObject,
}
impl Instrumentation for CompletionProbe {
    fn begin_complete_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        (self.object)(parameters);
        Ok(None)
    }
    fn begin_field_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        (self.field)(parameters);
        Ok(None)
    }
}

/// Upstream also tests this for mutations and subscriptions, with incremental delivery. Without it,
/// these complete nothing until all their fields are fetched.
#[tokio::test]
async fn an_operation_without_defer_waits_for_sibling_fields_before_completing_object_fields() {
    let sdl = "type Query { item: Item } type Item { fast: Int!, slow: Int }";
    let (completion_started, slow) = (signal::<()>(), signal::<EngineValue>());
    let was_resolved = Arc::new(Mutex::new(None));
    let slow_value = deferred(&slow);
    let mut setup = Setup::new(sdl)
        .fetch_value("Query.item", json!({"fast": 1}))
        .fetch("Item.slow", move |_| later(slow_value.clone()));
    let (started, probed, is_resolved) = (completion_started.clone(), deferred(&slow), was_resolved.clone());
    setup.instrumentation = Arc::new(CompletionProbe {
        object: Box::new(move |parameters| {
            if parameters.path().to_string() == "/item" {
                started.complete(());
            }
        }),
        field: Box::new(move |parameters| {
            if parameters.path().to_string() == "/item/fast" {
                *is_resolved.lock().unwrap() = Some(probed.is_completed());
            }
        }),
    });
    let execution = setup.start("{ item { fast slow } }");
    let started = completion_started.deferred().clone().into_future();
    tokio::time::timeout(Duration::from_secs(5), started).await.expect("not started").unwrap();
    tokio::task::yield_now().await;
    slow.complete(json_value(json!(2)));
    let result = execution.await.unwrap().unwrap();
    assert_eq!(Some(true), *was_resolved.lock().unwrap());
    assert_eq!(json!({"item": {"fast": 1, "slow": 2}}), data(&result));
    assert!(result.errors.is_empty());
}

/// A panic is what an `Error` is on the JVM.
#[tokio::test]
async fn a_panic_in_a_data_fetcher_fails_the_request() {
    let setup =
        Setup::new("type Query { field: String }").fetch("Query.field", |_| panic!("Fatal invariant violation"));
    let failure = setup.try_run("{ field }").await.unwrap_err();
    assert!(format!("{failure:?}").contains("Fatal invariant violation"), "{failure:?}");
}

#[tokio::test]
async fn a_panic_in_a_pending_fetcher_cancels_the_request_and_its_siblings() {
    struct OnDrop(Arc<AtomicBool>);
    impl Drop for OnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let was_dropped = Arc::new(AtomicBool::new(false));
    let dropped = was_dropped.clone();
    let setup = Setup::new("type Query { failed: String sibling: String }")
        .fetch("Query.failed", |environment| {
            later(environment.parameters.scope().start_deferred(async {
                tokio::task::yield_now().await;
                panic!("broken resolver")
            }))
        })
        .fetch("Query.sibling", move |environment| {
            let guard = OnDrop(dropped.clone());
            later(environment.parameters.scope().start_deferred(async move {
                let _guard = guard;
                std::future::pending().await
            }))
        });
    let failure = setup.try_run("{ failed sibling }").await.unwrap_err();
    assert!(failure.is_cancellation(), "{failure:?}");
    assert!(format!("{failure:?}").contains("broken resolver"), "{failure:?}");
    assert!(was_dropped.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_cancelled_fetcher_only_fails_its_own_field() {
    for is_already_cancelled in [false, true] {
        let source = signal::<EngineValue>();
        if is_already_cancelled {
            source.deferred().cancel(crate::deferred::job::cancellation("resolver cancelled"));
        }
        let failed = deferred(&source);
        let setup = Setup::new("type Query { failed: String sibling: String }")
            .fetch("Query.failed", move |_| later(failed.clone()))
            .fetch("Query.sibling", move |_| {
                source.deferred().cancel(crate::deferred::job::cancellation("resolver cancelled"));
                value(json!("sibling result"))
            });
        let result = setup.run("{ failed sibling }").await;
        assert_eq!(json!({"failed": null, "sibling": "sibling result"}), data(&result));
        assert_eq!("/failed", result.errors[0].path.as_ref().unwrap().to_string());
        assert_eq!(1, result.errors.len());
    }
}

type Seen = Arc<Mutex<Vec<(JsonValue, Option<Throwable>)>>>;
struct CompletionRecorder {
    seen: Seen,
    failure: Option<Throwable>,
}
impl Observer<JsonValue> for CompletionRecorder {
    fn on_completed(&self, result: Result<&JsonValue, &Throwable>) -> Outcome<()> {
        let entry = (result.ok().cloned().unwrap_or_default(), result.err().cloned());
        self.seen.lock().unwrap().push(entry);
        self.failure.clone().map_or(Ok(()), Err)
    }
}
struct FieldCompletionInstrumentation {
    seen: Seen,
    failure: Option<Throwable>,
}
impl Instrumentation for FieldCompletionInstrumentation {
    fn begin_field_completion(&self, _: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(Some(Arc::new(CompletionRecorder { seen: self.seen.clone(), failure: self.failure.clone() })))
    }
}

#[tokio::test]
async fn a_failure_of_instrumentation_during_field_completion_is_an_error_of_the_response() {
    let mut setup = Setup::new("type Query { brokenField: String }").fetch_value("Query.brokenField", json!("Valid"));
    let failure = Some(error("Forced field completion error"));
    setup.instrumentation = Arc::new(FieldCompletionInstrumentation { seen: Seen::default(), failure });
    let result = setup.run("{ brokenField }").await;
    // The object around the field becomes null, although the field may be null itself.
    assert_eq!(None, result.data);
    assert!(errors(&result)[0].contains("Forced field completion error"), "{:?}", errors(&result));
}

#[tokio::test]
async fn field_completion_is_observed() {
    let run = |mut setup: Setup| async move {
        let seen = Seen::default();
        setup.instrumentation = Arc::new(FieldCompletionInstrumentation { seen: seen.clone(), failure: None });
        setup.run("{ field }").await;
        let seen = seen.lock().unwrap().clone();
        assert_eq!(1, seen.len());
        seen[0].clone()
    };
    let new = || Setup::new("type Query { field: String }");

    let (completed, failure) = run(new().fetch_value("Query.field", json!("hello"))).await;
    assert_eq!((json!("hello"), true), (completed, failure.is_none()));

    let thrown = error("resolver blew up");
    let own = thrown.clone();
    let (_, failure) = run(new().fetch("Query.field", move |_| Err(own.clone()))).await;
    assert!(thrown.same(&failure.unwrap()), "the original failure");

    let denied = error("permission denied");
    let own = denied.clone();
    let checker = TestChecker::new(move |_, _| Ok(super::execution_test_helpers::denied(&own)));
    let setup = new().fetch_value("Query.field", json!("hello")).field_checker("Query.field", checker);
    let (_, failure) = run(setup).await;
    assert!(denied.same(&failure.unwrap()), "the original failure of the check");
}

#[tokio::test]
async fn fetchers_know_the_objects_that_results_are_stored_in() {
    for (query, root, is_same) in [("{ field }", "Query", true), ("mutation { field }", "Mutation", false)] {
        let seen = Arc::new(Mutex::new(None));
        let parameters = seen.clone();
        let setup = Setup::new("type Query { field: Int } type Mutation { field: Int }");
        let setup = setup.fetch(&format!("{root}.field"), move |environment: &Arc<DataFetchingEnvironment>| {
            *parameters.lock().unwrap() = Some(environment.parameters.clone());
            value(json!(0))
        });
        setup.data(query).await;
        let parameters = seen.lock().unwrap().take().unwrap();
        assert_eq!(root, parameters.constants.root_engine_result.object_type().name.as_str());
        assert_eq!(root, parameters.current_object_engine_result.object_type().name.as_str());
        assert_eq!("Query", parameters.query_engine_result.object_type().name.as_str());
        assert_eq!(is_same, parameters.constants.root_engine_result.same(&parameters.query_engine_result));
    }
}

#[tokio::test]
async fn merges_fields_without_arguments() {
    let counts = Arc::new([const { AtomicUsize::new(0) }; 3]);
    let counting = |index: usize, json: JsonValue| {
        let counts = counts.clone();
        move |_: &Arc<DataFetchingEnvironment>| {
            counts[index].fetch_add(1, Ordering::SeqCst);
            value(json.clone())
        }
    };
    let sdl = "type Query { foo: Foo } type Foo { bar: Bar baz: String }
        type Bar { one: String two: String nestedBar: Bar }";
    let setup = Setup::new(sdl)
        .fetch_value("Query.foo", json!({}))
        .fetch("Foo.bar", counting(0, json!({})))
        .fetch_value("Foo.baz", json!("baz"))
        .fetch("Bar.one", counting(1, json!("one")))
        .fetch("Bar.two", counting(2, json!("two")))
        .fetch_value("Bar.nestedBar", json!({}));
    let query = "{ foo { bar { one nestedBar { two } } bar { one two } bar { two nestedBar { one two } } baz } }";
    let expected = json!({"foo": {
        "bar": {"one": "one", "nestedBar": {"one": "one", "two": "two"}, "two": "two"},
        "baz": "baz",
    }});
    assert_eq!(expected, setup.data(query).await);
    // `one` and `two` run once in `bar`, and once in `nestedBar`.
    assert_eq!([1, 2, 2], [0, 1, 2].map(|index: usize| counts[index].load(Ordering::SeqCst)));
}

#[tokio::test]
async fn merges_fields_with_arguments() {
    let (bars, values) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let (bar_count, value_count) = (bars.clone(), values.clone());
    let sdl = "type Query { foo: Foo } type Foo { bar(arg: Int): Bar baz: String }
        type Bar { value(multiplier: Int): Int otherValue: String }";
    let setup = Setup::new(sdl)
        .fetch_value("Query.foo", json!({}))
        .fetch("Foo.bar", move |environment| {
            bar_count.fetch_add(1, Ordering::SeqCst);
            value(json!({"inputArg": environment.arguments()["arg"]}))
        })
        .fetch_value("Foo.baz", json!("baz"))
        .fetch("Bar.value", move |environment| {
            value_count.fetch_add(1, Ordering::SeqCst);
            let source = environment.parameters.source.to_json().unwrap();
            let multiplier = environment.arguments()["multiplier"].as_i64().unwrap();
            let product = source["inputArg"].as_i64().unwrap() * multiplier;
            value(json!(product))
        })
        .fetch_value("Bar.otherValue", json!("constant"));
    let query = "{ foo {
        bar(arg: 5) { value(multiplier: 2) value(multiplier: 2) otherValue }
        bar(arg: 5) { value2: value(multiplier: 3) otherValue }
        bar2: bar(arg: 10) { value(multiplier: 2) otherValue }
        baz
    } }";
    let expected = json!({"foo": {
        "bar": {"value": 10, "otherValue": "constant", "value2": 15},
        "bar2": {"value": 20, "otherValue": "constant"},
        "baz": "baz",
    }});
    assert_eq!(expected, setup.data(query).await);
    assert_eq!((2, 3), (bars.load(Ordering::SeqCst), values.load(Ordering::SeqCst)));
}

#[tokio::test]
async fn merges_fields_with_all_kinds_of_arguments() {
    let cases = [
        ("value: String", "String", r#"value: "hello""#, r#"value: "different""#),
        ("value: Int", "Int", "value: 42", "value: 43"),
        ("value: Float", "Float", "value: 3.14", "value: 3.15"),
        ("value: Boolean", "Boolean", "value: true", "value: false"),
        ("value: TestEnum", "TestEnum", "value: ONE", "value: TWO"),
        ("value: [Int]", "[Int]", "value: [1, 2, 3]", "value: [1, 2, 4]"),
        (
            "value: ComplexInput",
            "Int",
            r#"value: {name: "test", count: 1, tags: ["a", "b"]}"#,
            r#"value: {name: "test", count: 2, tags: ["a", "b"]}"#,
        ),
        ("value: Int, other: String", "Int", r#"value: 1, other: "a""#, r#"value: 1, other: "b""#),
    ];
    for (arguments, output, first, second) in cases {
        let sdl = format!(
            "type Query {{ field({arguments}): {output} }} enum TestEnum {{ ONE TWO }}
            input ComplexInput {{ name: String count: Int tags: [String] }}"
        );
        let seen = Arc::new(Mutex::new(vec![]));
        let calls = seen.clone();
        let setup = Setup::new(&sdl).fetch("Query.field", move |environment| {
            calls.lock().unwrap().push(JsonValue::Object(environment.arguments().clone()));
            let argument = environment.arguments()["value"].clone();
            value(argument.get("count").cloned().unwrap_or(argument))
        });
        let query = format!("{{ a: field({first}) a: field({first}) b: field({second}) }}");
        let data = setup.data(&query).await;
        let calls = seen.lock().unwrap().clone();
        assert_eq!(2, calls.len(), "{arguments}");
        let output = |call: &JsonValue| call["value"].get("count").cloned().unwrap_or(call["value"].clone());
        assert_eq!(json!({"a": output(&calls[0]), "b": output(&calls[1])}), data);
    }
}

#[tokio::test]
async fn results_with_errors_can_be_nested_in_lists() {
    let item = |value: i32| EngineValue::from(DataFetcherResult {
        data: json!({"value": value}).into(),
        ..DataFetcherResult::default()
    });
    let sdl = "type Query { matrix: [[MatrixItem]] } type MatrixItem { value: Int errorProneValue: Int }";
    let setup = Setup::new(sdl)
        .fetch("Query.matrix", move |_| {
            // The error has no path of its own.
            let failed = DataFetcherResult {
                errors: vec![GraphQLError::new("Error at [0][1]")],
                ..DataFetcherResult::default()
            };
            let rows = [vec![item(1), failed.into()], vec![item(3), item(4)]];
            Ok(Value::Sync(rows.map(EngineValue::from).to_vec().into()))
        })
        .fetch("MatrixItem.errorProneValue", |environment| {
            let number = environment.parameters.source.to_json().unwrap()["value"].as_i64().unwrap();
            let result = match number % 2 {
                0 => DataFetcherResult {
                    errors: vec![environment.error(format!("Even value: {number}"))],
                    ..DataFetcherResult::default()
                },
                _ => DataFetcherResult { data: json!(number).into(), ..DataFetcherResult::default() },
            };
            Ok(Value::Sync(result.into()))
        });
    let result = setup.run("{ matrix { value errorProneValue } }").await;
    let expected = json!({"matrix": [
        [{"value": 1, "errorProneValue": 1}, null],
        [{"value": 3, "errorProneValue": 3}, {"value": 4, "errorProneValue": null}],
    ]});
    assert_eq!(expected, data(&result));
    let errors = errors(&result);
    assert_eq!(2, errors.len(), "{errors:?}");
    assert!(errors.iter().any(|error| error.ends_with("Error at [0][1]")), "{errors:?}");
    assert!(errors.contains(&"/matrix[1][1]/errorProneValue: Even value: 4".to_owned()), "{errors:?}");
}

type Events = Arc<Mutex<Vec<String>>>;
struct Recorder(Events);
struct RecordingObserver {
    name: String,
    events: Events,
}
impl<T> Observer<T> for RecordingObserver {
    fn on_dispatched(&self) -> Outcome<()> {
        self.events.lock().unwrap().push(format!("{} dispatched", self.name));
        Ok(())
    }
    fn on_completed(&self, result: Result<&T, &Throwable>) -> Outcome<()> {
        assert!(result.is_ok());
        self.events.lock().unwrap().push(format!("{} completed", self.name));
        Ok(())
    }
}
impl Recorder {
    fn observe(&self, name: &str, path: String) -> Arc<RecordingObserver> {
        Arc::new(RecordingObserver { name: format!("{name} {path}"), events: self.0.clone() })
    }
}
impl Instrumentation for Recorder {
    fn begin_fetch_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        Ok(Some(self.observe("fetch object", parameters.path().to_string())))
    }
    fn begin_complete_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(Some(self.observe("complete object", parameters.path().to_string())))
    }
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        Ok(Some(self.observe("execute", parameters.path().to_string())))
    }
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        Ok(Some(self.observe("fetch", environment.path().to_string())))
    }
    fn begin_field_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(Some(self.observe("complete", parameters.path().to_string())))
    }
}

#[tokio::test]
async fn instrumentation_observes_every_step_once() {
    let events = Events::default();
    let mut setup = Setup::new("type Query { greeting: String farewell: String }")
        .fetch_value("Query.greeting", json!("Hello, World!"))
        .fetch_value("Query.farewell", json!("Goodbye, World!"));
    setup.instrumentation = Arc::new(Recorder(events.clone()));
    let expected = json!({"greeting": "Hello, World!", "farewell": "Goodbye, World!"});
    assert_eq!(expected, setup.data("{ greeting farewell }").await);

    let mut steps: Vec<String> = vec!["fetch object ".into(), "complete object ".into()];
    for step in ["execute", "fetch", "complete"] {
        steps.extend(["greeting", "farewell"].map(|field| format!("{step} /{field}")));
    }
    let mut expected: Vec<_> =
        steps.iter().flat_map(|step| [format!("{step} dispatched"), format!("{step} completed")]).collect();
    let mut events = events.lock().unwrap().clone();
    expected.sort();
    events.sort();
    assert_eq!(expected, events);
}

#[tokio::test]
async fn mutation_fields_are_resolved_serially() {
    let count = 1000;
    let counter = AtomicUsize::new(0);
    let setup = Setup::new("type Query { empty: Int } type Mutation { x(i: Int): Int }")
        .fetch("Mutation.x", move |_| value(json!(counter.fetch_add(1, Ordering::SeqCst))));
    let fields: String = (0..count).map(|i| format!("x_{i}: x(i: {i})\n")).collect();
    let data = setup.data(&format!("mutation {{ {fields} }}")).await;
    let expected: serde_json::Map<_, _> = (0..count).map(|i| (format!("x_{i}"), json!(i))).collect();
    assert_eq!(JsonValue::Object(expected), data);
}

/// Records when fields start and end. Each field has a result that the test completes.
#[derive(Clone, Default)]
struct Probe(Events);
impl Probe {
    fn fetcher(
        &self,
        name: &'static str,
        result: &Arc<CompletableDeferred<EngineValue>>,
    ) -> impl Fn(&Arc<DataFetchingEnvironment>) -> super::execution_test_helpers::Fetched + Send + Sync + 'static {
        let (events, result) = (self.0.clone(), deferred(result));
        move |_| {
            events.lock().unwrap().push(format!("{name}:start"));
            let events = events.clone();
            later(result.then_apply(move |value| {
                events.lock().unwrap().push(format!("{name}:end"));
                Ok(value)
            }))
        }
    }
    fn events(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
    async fn wait_for(&self, event: &str) {
        let wait = async {
            while !self.events().iter().any(|seen| seen == event) {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), wait).await.expect(event);
    }
}

/// Completes the fields in this order. Each must have started by then, and none of those after it.
async fn assert_serial(setup: Setup, fields: &[(&'static str, &str)], query: &str, expected: JsonValue) {
    let probe = Probe::default();
    let results: Vec<_> = fields.iter().map(|_| signal::<EngineValue>()).collect();
    let mut setup = setup;
    for ((name, type_name), result) in fields.iter().zip(&results) {
        setup = setup.fetch(&format!("{type_name}.{name}"), probe.fetcher(name, result));
    }
    let execution = setup.start(query);
    let mut events = vec![];
    for (index, ((name, _), result)) in fields.iter().zip(&results).enumerate() {
        probe.wait_for(&format!("{name}:start")).await;
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        events.push(format!("{name}:start"));
        assert_eq!(events, probe.events());
        result.complete(json_value(json!(index + 1)));
        events.push(format!("{name}:end"));
    }
    let result = execution.await.unwrap().unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(expected, data(&result));
    assert_eq!(events, probe.events());
}

#[tokio::test]
async fn mutation_fields_wait_for_the_previous_field_to_finish() {
    let setup = Setup::new("type Query { empty: Int } type Mutation { m1: Int m2: Int m3: Int }");
    let fields = [("m1", "Mutation"), ("m2", "Mutation"), ("m3", "Mutation")];
    assert_serial(setup, &fields, "mutation { m1 m2 m3 }", json!({"m1": 1, "m2": 2, "m3": 3})).await;
}

#[tokio::test]
async fn fields_in_mutation_namespaces_wait_for_the_previous_field_to_finish() {
    let sdl = "directive @namespaceType on OBJECT
        type Query { empty: Int }
        type Mutation { n1: First n2: Second m5: Int }
        type First @namespaceType { m1: Int m2: Int }
        type Second @namespaceType { m3: Int m4: Int }";
    let setup = Setup::new(sdl).fetch_value("Mutation.n1", json!({})).fetch_value("Mutation.n2", json!({}));
    let fields = [("m1", "First"), ("m2", "First"), ("m3", "Second"), ("m4", "Second"), ("m5", "Mutation")];
    let expected = json!({"n1": {"m1": 1, "m2": 2}, "n2": {"m3": 3, "m4": 4}, "m5": 5});
    assert_serial(setup, &fields, "mutation { n1 { m1 m2 } n2 { m3 m4 } m5 }", expected).await;

    let sdl = "directive @namespaceType on OBJECT
        type Query { empty: Int }
        type Mutation { namespace: Outer }
        type Outer @namespaceType { nested: Nested }
        type Nested @namespaceType { m1: Int m2: Int }";
    let setup = Setup::new(sdl).fetch_value("Mutation.namespace", json!({})).fetch_value("Outer.nested", json!({}));
    let expected = json!({"namespace": {"nested": {"m1": 1, "m2": 2}}});
    let fields = [("m1", "Nested"), ("m2", "Nested")];
    assert_serial(setup, &fields, "mutation { namespace { nested { m1 m2 } } }", expected).await;
}

#[tokio::test]
async fn selections_that_a_checker_requires_on_a_mutation_namespace_are_serial() {
    let sdl = "directive @namespaceType on OBJECT
        type Query { empty: Int }
        type Mutation { namespace: Namespace }
        type Namespace @namespaceType { checked: Int m1: Int m2: Int }";
    let checker = TestChecker::new(|_, data| {
        assert_eq!(Some(json!(1)), data["key"].get_or_null("m1")?.to_json());
        assert_eq!(Some(json!(2)), data["key"].get_or_null("m2")?.to_json());
        Ok(CheckerResult::Success)
    });
    let setup = Setup::new(sdl)
        .fetch_value("Mutation.namespace", json!({}))
        .fetch_value("Namespace.checked", json!(3))
        .field_checker("Namespace.checked", checker.requiring("key", "Namespace", "m1 m2"));
    let fields = [("m1", "Namespace"), ("m2", "Namespace")];
    let expected = json!({"namespace": {"checked": 3}});
    assert_serial(setup, &fields, "mutation { namespace { checked } }", expected).await;
}

/// All fields start before any of them is complete.
async fn assert_parallel(setup: Setup, fields: &[(&'static str, &str)], query: &str, expected: JsonValue) {
    let probe = Probe::default();
    let results: Vec<_> = fields.iter().map(|_| signal::<EngineValue>()).collect();
    let mut setup = setup;
    for ((name, type_name), result) in fields.iter().zip(&results) {
        setup = setup.fetch(&format!("{type_name}.{name}"), probe.fetcher(name, result));
    }
    let execution = setup.start(query);
    for (name, _) in fields {
        probe.wait_for(&format!("{name}:start")).await;
    }
    for (index, result) in results.iter().enumerate() {
        result.complete(json_value(json!(index + 1)));
    }
    assert_eq!(expected, data(&execution.await.unwrap().unwrap()));
}

#[tokio::test]
async fn query_fields_and_mutation_payloads_are_not_serial() {
    let sdl = "directive @namespaceType on OBJECT
        type Query { f1: Int f2: Int namespace: Namespace }
        type Namespace @namespaceType { f3: Int f4: Int }";
    let setup = Setup::new(sdl).fetch_value("Query.namespace", json!({}));
    let fields = [("f1", "Query"), ("f2", "Query"), ("f3", "Namespace"), ("f4", "Namespace")];
    let expected = json!({"f1": 1, "f2": 2, "namespace": {"f3": 3, "f4": 4}});
    assert_parallel(setup, &fields, "{ f1 f2 namespace { f3 f4 } }", expected).await;

    let sdl = "type Query { empty: Int } type Mutation { update: Payload } type Payload { f1: Int f2: Int }";
    let setup = Setup::new(sdl).fetch_value("Mutation.update", json!({}));
    let expected = json!({"update": {"f1": 1, "f2": 2}});
    assert_parallel(setup, &[("f1", "Payload"), ("f2", "Payload")], "mutation { update { f1 f2 } }", expected).await;
}

#[tokio::test]
async fn mutations_and_subscriptions_are_not_fetched_if_their_check_fails() {
    let sdl = "directive @namespaceType on OBJECT
        type Query { empty: Int }
        type Mutation { field: Int namespace: Namespace }
        type Subscription { field: Int }
        type Namespace @namespaceType { field: Int }";
    let cases = [
        ("Mutation", "mutation { field }", json!({"field": null})),
        ("Subscription", "subscription { field }", json!({"field": null})),
        ("Namespace", "mutation { namespace { field } }", json!({"namespace": {"field": null}})),
    ];
    for (type_name, query, expected) in cases {
        let was_fetched = Arc::new(AtomicBool::new(false));
        let fetched = was_fetched.clone();
        let coordinate = format!("{type_name}.field");
        let setup = Setup::new(sdl)
            .fetch_value("Mutation.namespace", json!({}))
            .fetch(&coordinate, move |_| {
                fetched.store(true, Ordering::SeqCst);
                value(json!(1))
            })
            .field_checker(&coordinate, TestChecker::denying("permission denied"));
        let result = setup.run(query).await;
        assert_eq!(expected, data(&result));
        assert_eq!(1, result.errors.len());
        assert!(result.errors[0].message.contains("permission denied"));
        assert!(!was_fetched.load(Ordering::SeqCst), "{query}");
    }
}

#[tokio::test]
async fn failures_of_mutation_fields_are_errors_of_the_fields() {
    let mut setup = Setup::new("type Query { empty: Int } type Mutation { x: Int y: Int z: Int }");
    for field in ["x", "y", "z"] {
        setup = setup.fetch(&format!("Mutation.{field}"), |_| Err(error("error!")));
    }
    let result = setup.run("mutation { x y z }").await;
    assert_eq!(json!({"x": null, "y": null, "z": null}), data(&result));
    let expected = ["x", "y", "z"].map(|f| format!("/{f}: Exception while fetching data (/{f}) : error!"));
    assert_eq!(expected.to_vec(), errors(&result));
}

#[tokio::test]
async fn the_end_of_a_request_stops_child_plans_that_still_run() {
    struct OnDrop(Arc<AtomicBool>);
    impl Drop for OnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let was_stopped = Arc::new(AtomicBool::new(false));
    let (started, stopped) = (signal::<()>(), was_stopped.clone());
    let has_started = started.deferred().clone();
    let setup = Setup::new("type Query { mainField: String hangingField: String }")
        .fetch("Query.mainField", move |environment| {
            let has_started = has_started.clone();
            later(environment.parameters.scope().start_deferred(async move {
                has_started.await?;
                Ok(json!("main").into())
            }))
        })
        .fetch("Query.hangingField", move |environment| {
            let guard = OnDrop(stopped.clone());
            started.complete(());
            later(environment.parameters.scope().start_deferred(async move {
                let _guard = guard;
                std::future::pending().await
            }))
        })
        .required(MockRegistry::default().field_resolver("Query.mainField", "hangingField", vec![]));
    assert_eq!(json!({"mainField": "main"}), setup.data("{ mainField }").await);
    assert!(was_stopped.load(Ordering::SeqCst));
}
