// Ported from OptimizedChainedInstrumentationTest.kt, ConditionallyEnabledInstrumentationTest.kt,
// TaggedMetricInstrumentationTest.kt, ExecutionInstrumentationContract.kt,
// FetchObjectInstrumentationFeatureTest.kt, FieldExecutionObservabilityFeatureTest.kt and
// ResolverInstrumentationFeatureContract.kt
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use apollo_compiler::ast::Document;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
use serde_json::{json, Value as JsonValue};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::graphql_error::GraphQLError;
use crate::api::ExecutionInput;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::chained::{ChainedInstrumentation, ConditionalInstrumentation};
use crate::runtime::instrumentation::{
    AccessCheck, AccessCheckParameters, Call, Instrumentation, NodeFetchingParameters, Observation, Observer,
    ResolverCall,
};
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};

type Log = Arc<Mutex<Vec<String>>>;

/// Writes down everything that it is told.
#[derive(Clone, Default)]
struct Recording {
    name: &'static str,
    log: Log,
    /// The step whose completion fails.
    fails_at: Option<&'static str>,
}
impl Recording {
    fn write(&self, what: impl std::fmt::Display) {
        self.log.lock().unwrap().push(format!("{} {what}", self.name));
    }
    fn observe<T>(&self, step: &'static str) -> Outcome<Observation<T>> {
        self.write(step);
        Ok(Some(Arc::new(RecordingObserver { recording: self.clone(), step })))
    }
}
struct RecordingObserver {
    recording: Recording,
    step: &'static str,
}
impl<T> Observer<T> for RecordingObserver {
    fn on_dispatched(&self) -> Outcome<()> {
        self.recording.write(format!("{} dispatched", self.step));
        Ok(())
    }
    fn on_completed(&self, result: Result<&T, &Throwable>) -> Outcome<()> {
        let outcome = if result.is_ok() { "completed" } else { "failed" };
        self.recording.write(format!("{} {outcome}", self.step));
        match self.recording.fails_at == Some(self.step) {
            true => Err(failure(format!("{} stops {}", self.recording.name, self.step))),
            false => Ok(()),
        }
    }
}
impl Instrumentation for Recording {
    fn instrument_execution_input(&self, input: ExecutionInput) -> Outcome<ExecutionInput> {
        self.write("input");
        Ok(input)
    }
    fn begin_execution(&self, _: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        self.observe("execution")
    }
    fn begin_parse(&self, _: &ExecutionInput) -> Outcome<Observation<Arc<Document>>> {
        self.observe("parse")
    }
    fn begin_validation(&self, _: &ExecutionInput, _: &Arc<Document>) -> Outcome<Observation<Vec<GraphQLError>>> {
        self.observe("validation")
    }
    fn begin_execute_operation(&self, _: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        self.observe("operation")
    }
    fn instrument_execution_result<'a>(
        &'a self,
        mut result: ExecutionResult,
        _: &'a ExecutionInput,
    ) -> BoxFuture<'a, Outcome<ExecutionResult>> {
        self.write("result");
        if let Some(data) = &mut result.data {
            data.insert(self.name.into(), json!(true));
        }
        async { Ok(result) }.boxed()
    }
    fn begin_fetch_object(&self, _: &ExecutionParameters) -> Outcome<Observation<()>> {
        self.observe("fetch object")
    }
    fn begin_complete_object(&self, _: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe("complete object")
    }
    fn begin_field_execution(&self, _: &ExecutionParameters) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.observe("execute field")
    }
    fn begin_field_fetching(&self, _: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        self.observe("fetch field")
    }
    fn begin_field_completion(&self, _: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe("complete field")
    }
    fn begin_field_list_completion(&self, _: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe("complete list")
    }
    fn begin_node_fetching(&self, _: &NodeFetchingParameters) -> Outcome<Observation<()>> {
        self.observe("fetch node")
    }
    fn instrument_data_fetcher(
        &self,
        fetcher: Arc<dyn DataFetcher>,
        _: &Arc<DataFetchingEnvironment>,
    ) -> Outcome<Arc<dyn DataFetcher>> {
        self.write("data fetcher");
        Ok(fetcher)
    }
    fn instrument_access_check(&self, check: AccessCheck, _: &AccessCheckParameters) -> Outcome<AccessCheck> {
        self.write("access check");
        Ok(check)
    }
}

/// Uses every step of an execution.
fn everything(instrumentation: Arc<dyn Instrumentation>) -> Runner {
    let sdl = "extend type Query { user: User numbers: [Int] } type User implements Node { id: ID! name: String }";
    let user =
        NodeResolver::new(
            |_, context| async move { Ok(object(context.full_schema(), "User", json!({"name": "Ada"}))) },
        );
    module(sdl)
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .value("Query.numbers", json!([1, 2]))
        .node("User", user)
        .checker("User.name", Checker::allowing())
        .config(|config| config.instrumentation = instrumentation)
        .engine()
}
const EVERYTHING: &str = "{ user { name } numbers }";

/// What one of the instrumentations wrote.
fn written(log: &Log, name: &str) -> Vec<String> {
    let prefix = format!("{name} ");
    log.lock().unwrap().iter().filter_map(|line| line.strip_prefix(&prefix).map(str::to_owned)).collect()
}

#[tokio::test]
async fn every_step_is_observed_once() {
    let recording = Recording { name: "a", ..Recording::default() };
    let result = everything(Arc::new(recording.clone())).run(EVERYTHING).await;
    assert_eq!(json!({"user": {"name": "Ada"}, "numbers": [1, 2], "a": true}), data(&result));
    let all = written(&recording.log, "a");
    let mut counts = BTreeMap::new();
    all.iter().for_each(|line| *counts.entry(line.as_str()).or_insert(0) += 1);
    for (step, times) in [
        ("execution", 1),
        ("parse", 1),
        ("validation", 1),
        ("operation", 1),
        ("fetch object", 2),
        ("complete object", 2),
        ("execute field", 3),
        ("fetch field", 3),
        ("complete field", 3),
        ("complete list", 1),
        ("fetch node", 1),
    ] {
        for step in [step.to_owned(), format!("{step} dispatched"), format!("{step} completed")] {
            assert_eq!(Some(times), counts.remove(step.as_str()), "{step}");
        }
    }
    assert_eq!(BTreeMap::from([("input", 1), ("data fetcher", 3), ("access check", 1), ("result", 1)]), counts);

    let before = ["input", "execution", "execution dispatched", "parse", "parse dispatched", "parse completed"];
    assert_eq!(before, all[..6]);
    let before = ["validation", "validation dispatched", "validation completed", "operation", "operation dispatched"];
    assert_eq!(before, all[6..11]);
    assert_eq!(["operation completed", "execution completed", "result"], all[all.len() - 3..]);
}

#[tokio::test]
async fn invalid_requests_are_observed_until_they_fail() {
    for (query, expected) in [
        ("{", &["parse", "parse dispatched", "parse failed"][..]),
        (
            "{ unknown }",
            &[
                "parse",
                "parse dispatched",
                "parse completed",
                "validation",
                "validation dispatched",
                "validation completed",
            ],
        ),
    ] {
        let recording = Recording { name: "a", ..Recording::default() };
        assert_eq!(1, everything(Arc::new(recording.clone())).run(query).await.errors.len());
        let all = written(&recording.log, "a");
        assert_eq!(["input", "execution", "execution dispatched"], all[..3]);
        assert_eq!(expected, &all[3..all.len() - 2]);
        assert_eq!(["execution completed", "result"], all[all.len() - 2..]);
    }
}

#[tokio::test]
async fn chained_instrumentations_are_called_in_order() {
    let log = Log::default();
    let recording = |name| Recording { name, log: log.clone(), fails_at: None };
    // The ones without any hooks have no part in this.
    struct Nothing;
    impl Instrumentation for Nothing {}
    let chained = ChainedInstrumentation::of(vec![
        Arc::new(Nothing),
        Arc::new(recording("a")),
        Arc::new(recording("b")),
        Arc::new(Nothing),
        Arc::new(recording("c")),
    ]);
    let result = everything(chained).run(EVERYTHING).await;
    // Every result is the input of the next one.
    let expected = json!({"user": {"name": "Ada"}, "numbers": [1, 2], "a": true, "b": true, "c": true});
    assert_eq!(expected, data(&result));
    let all = written(&log, "a");
    assert!(all.len() > 50);
    assert_eq!((&all, &all), (&written(&log, "b"), &written(&log, "c")));
    let names: String = log.lock().unwrap().iter().map(|line| &line[..1]).collect();
    assert_eq!("abc".repeat(all.len()), names);
}

#[test]
fn a_chain_observes_fields_if_one_of_its_parts_does() {
    struct Requests;
    impl Instrumentation for Requests {
        fn observes_fields(&self) -> bool {
            false
        }
    }
    let chain = |all| ChainedInstrumentation::of(all).observes_fields();
    assert!(!chain(vec![]));
    assert!(!chain(vec![Arc::new(Requests), Arc::new(Requests)]));
    assert!(chain(vec![Arc::new(Requests), Arc::new(Recording::default())]));

    let sometimes = |is_enabled| ConditionalInstrumentation {
        instrumentation: Arc::new(Recording::default()),
        is_enabled: move |_: &ExecutionInput| Ok(is_enabled),
    };
    let input = ExecutionInput::new("{ a }");
    assert!(!sometimes(false).observes_fields());
    assert!(sometimes(true).for_request(&input).unwrap().unwrap().observes_fields());
}

#[tokio::test]
async fn a_failed_callback_keeps_the_next_ones_from_being_called() {
    let log = Log::default();
    let recording = |name, fails_at| Recording { name, log: log.clone(), fails_at };
    let chained = ChainedInstrumentation::of(vec![
        Arc::new(recording("a", None)),
        Arc::new(recording("b", Some("operation"))),
        Arc::new(recording("c", None)),
    ]);
    let execution = everything(chained).engine;
    let failure = execution.execute(ExecutionInput::new(EVERYTHING), false).await.err().unwrap();
    assert_eq!("b stops operation", (*failure).to_string());
    let completed = |name| written(&log, name).contains(&"operation completed".to_owned());
    assert_eq!([true, true, false], ["a", "b", "c"].map(completed));
    assert!(written(&log, "c").contains(&"execution failed".to_owned()));
}

#[tokio::test]
async fn instrumentations_can_be_enabled_for_some_requests() {
    let log = Log::default();
    let recording = |name| Arc::new(Recording { name, log: log.clone(), fails_at: None });
    let decisions = Arc::new(Mutex::new(0));
    let decided = decisions.clone();
    let is_enabled = move |input: &ExecutionInput| {
        *decided.lock().unwrap() += 1;
        Ok(input.operation_text().starts_with("query Enabled"))
    };
    let conditional = Arc::new(ConditionalInstrumentation { instrumentation: recording("a"), is_enabled });
    for chained in [false, true] {
        let instrumentation: Arc<dyn Instrumentation> = match chained {
            false => conditional.clone(),
            true => ChainedInstrumentation::of(vec![conditional.clone(), recording("b")]),
        };
        let runner = everything(instrumentation);
        for (query, is_enabled) in [("query Enabled ", true), ("query Disabled ", false), ("query Enabled ", true)] {
            log.lock().unwrap().clear();
            *decisions.lock().unwrap() = 0;
            runner.run(&format!("{query}{EVERYTHING}")).await;
            assert_eq!(1, *decisions.lock().unwrap());
            let all = if is_enabled { 63 } else { 0 };
            assert_eq!(all, written(&log, "a").len());
            assert_eq!(chained, !written(&log, "b").is_empty());
        }
    }
}

/// The meters of this instrumentation with their labels, and how often each was recorded. This takes
/// the values out of the recorder.
fn recorded(snapshotter: &Snapshotter) -> BTreeSet<String> {
    let names = ["cortenql.execution", "cortenql.operation", "cortenql.field"];
    let metrics = snapshotter.snapshot().into_vec().into_iter().filter(|(key, ..)| names.contains(&key.key().name()));
    let metrics = metrics.map(|(key, _, _, value)| {
        let DebugValue::Histogram(values) = value else { panic!("not a duration") };
        assert!(values.iter().all(|seconds| (0.0..5.0).contains(&seconds.into_inner())));
        let labels = key.key().labels().map(|label| format!("{}={} ", label.key(), label.value()));
        format!("{} {}x{}", key.key().name(), labels.collect::<String>(), values.len())
    });
    metrics.collect()
}

#[tokio::test]
async fn durations_are_recorded() {
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    let failing = Resolver::new(|_| async move { Err::<JsonValue, _>(failure("broken")) });
    let sdl = "extend type Query { user: User required: User! failing: Int } type User { name: String }";
    let runner = module(sdl)
        .object("Query.user", json!({"name": "Ada"}))
        .object("Query.required", json!({"name": "Ada"}))
        .field("Query.failing", failing)
        .config(|config| config.meter_registry = Some(Arc::new(recorder)))
        .engine();
    let query = "query Named { user { name } again: user { name } required { name } }";
    let named = ExecutionInput::builder().operation_text(query).operation_name("Named").build().unwrap();
    runner.run_input(named).await;
    let expected = [
        "cortenql.execution operation_name=Named success=true x1",
        "cortenql.operation operation_name=Named success=true x1",
        "cortenql.field operation_name=Named field=Query.user success=true x2",
        "cortenql.field operation_name=Named field=Query.required success=true x1",
    ];
    assert_eq!(BTreeSet::from(expected.map(String::from)), recorded(&snapshotter));

    // The name of the operation is only known from the document.
    runner.run("query Named { failing }").await;
    let expected = [
        "cortenql.execution success=false x1",
        "cortenql.operation operation_name=Named success=false x1",
        "cortenql.field operation_name=Named field=Query.failing success=false x1",
    ];
    let recorded_now: BTreeSet<_> = recorded(&snapshotter).into_iter().filter(|line| !line.ends_with("x0")).collect();
    assert_eq!(BTreeSet::from(expected.map(String::from)), recorded_now);

    runner.run("{ unknown }").await;
    let recorded_now: BTreeSet<_> = recorded(&snapshotter).into_iter().filter(|line| !line.ends_with("x0")).collect();
    assert_eq!(BTreeSet::from(["cortenql.execution success=false x1".to_owned()]), recorded_now);
}

#[tokio::test]
async fn only_fields_with_a_resolver_are_timed() {
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    let sdl = "extend type Query { user: User } type User { name: String checked: String friends: Int! }";
    let runner = module(sdl)
        .object("Query.user", json!({"name": "Ada", "checked": "yes"}))
        .field("User.friends", Resolver::value(json!(3)))
        .checker("User.checked", Checker::allowing())
        .config(|config| config.meter_registry = Some(Arc::new(recorder)))
        .engine();
    let expected = json!({"user": {"name": "Ada", "checked": "yes", "friends": 3}});
    runner.assert_data("{ user { name checked friends } }", expected).await;
    let expected = [
        "cortenql.execution success=true x1",
        "cortenql.operation success=true x1",
        "cortenql.field field=Query.user success=true x1",
        "cortenql.field field=User.friends success=true x1",
    ];
    assert_eq!(BTreeSet::from(expected.map(String::from)), recorded(&snapshotter));
}

/// Counts the resolvers that are done when an object is fetched.
struct CountAtEnd {
    done: Arc<Mutex<usize>>,
    at_end: Arc<Mutex<Vec<usize>>>,
}
impl Observer<()> for CountAtEnd {
    fn on_completed(&self, _: Result<&(), &Throwable>) -> Outcome<()> {
        self.at_end.lock().unwrap().push(*self.done.lock().unwrap());
        Ok(())
    }
}
impl Instrumentation for CountAtEnd {
    fn begin_fetch_object(&self, _: &ExecutionParameters) -> Outcome<Observation<()>> {
        Ok(Some(Arc::new(Self { done: self.done.clone(), at_end: self.at_end.clone() })))
    }
}

#[tokio::test]
async fn an_object_is_fetched_when_all_its_fields_are() {
    for operation in ["query", "mutation"] {
        let (done, at_end) = (Arc::new(Mutex::new(0)), Arc::new(Mutex::new(Vec::new())));
        let slow = || {
            let done = done.clone();
            Resolver::new(move |_| {
                let done = done.clone();
                async move {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    *done.lock().unwrap() += 1;
                    Ok(json!("value"))
                }
            })
        };
        let sdl = "extend type Query { a: String b: String } extend type Mutation { a: String b: String }";
        let runner = module(sdl)
            .field("Query.a", slow())
            .field("Query.b", slow())
            .field("Mutation.a", slow())
            .field("Mutation.b", slow())
            .config(|config| {
                config.instrumentation = Arc::new(CountAtEnd { done: done.clone(), at_end: at_end.clone() })
            })
            .engine();
        runner.assert_data(&format!("{operation} {{ a b }}"), json!({"a": "value", "b": "value"})).await;
        assert_eq!(vec![2], *at_end.lock().unwrap(), "{operation}");
    }
}

/// What each field was needed for, and whose resolver gave it.
#[derive(Default)]
struct Attributions {
    required_by: Mutex<BTreeMap<String, Vec<String>>>,
    resolved_by: Mutex<BTreeMap<String, String>>,
}
impl Attributions {
    fn probe(self: &Arc<Self>) -> Probe {
        let attributions = self.clone();
        let on_step = move |step, parameters: &Arc<ExecutionParameters>| {
            attributions.see(step, parameters);
            Ok(())
        };
        Probe { every_field_has_a_result: true, on_step: Some(Arc::new(on_step)), ..Probe::default() }
    }
    fn see(&self, step: Step, parameters: &Arc<ExecutionParameters>) {
        let info = &parameters.step_info;
        let field = || format!("{}.{}", info.object_type().unwrap().name, info.field_definition().unwrap().name);
        if step == Step::ExecuteField {
            let attribution = parameters.plan.attribution.as_ref().and_then(|attribution| attribution.to_tag_string());
            let attribution = attribution.unwrap_or("none").to_owned();
            self.required_by.lock().unwrap().entry(field()).or_default().push(attribution);
        }
        if step == Step::FetchField {
            let environment = DataFetchingEnvironment::new(parameters).unwrap();
            if let Some(metadata) = environment.resolver_metadata() {
                self.resolved_by.lock().unwrap().insert(field(), metadata.name.clone());
            }
        }
    }
}

#[tokio::test]
async fn fields_know_what_they_are_needed_for() {
    let needs_id = |name| {
        let resolver = Resolver::new(|call| async move { call.object.json("id") });
        resolver.named(name).object(required("Query", "id"))
    };
    for (query, id, first) in [
        ("query Q { first }", &["RESOLVER:first-resolver"][..], &["OPERATION:Q"][..]),
        ("{ first }", &["RESOLVER:first-resolver"], &["none"]),
        (
            "query Q { a: first b: first }",
            &["RESOLVER:first-resolver", "RESOLVER:first-resolver"],
            &["OPERATION:Q", "OPERATION:Q"],
        ),
        ("query Q { id first }", &["OPERATION:Q", "RESOLVER:first-resolver"], &["OPERATION:Q"]),
        ("query Q { first second }", &["RESOLVER:first-resolver", "RESOLVER:second-resolver"], &["OPERATION:Q"]),
    ] {
        let attributions = Arc::new(Attributions::default());
        let runner = module("extend type Query { id: String first: String second: String }")
            .field("Query.id", Resolver::value(json!("1")).named("id-resolver"))
            .field("Query.first", needs_id("first-resolver"))
            .field("Query.second", needs_id("second-resolver"))
            .config(|config| config.probe = attributions.probe())
            .engine();
        assert!(runner.run(query).await.errors.is_empty());
        let required_by = |field| {
            let mut required_by = attributions.required_by.lock().unwrap()[field].clone();
            required_by.sort();
            required_by
        };
        // Aliases share their result, so the resolver and its requirements may run only once.
        let ids: BTreeSet<_> = required_by("Query.id").into_iter().collect();
        assert_eq!(id.iter().map(|id| id.to_string()).collect::<BTreeSet<_>>(), ids, "{query}");
        assert_eq!(first, required_by("Query.first"), "{query}");
        let resolved_by = attributions.resolved_by.lock().unwrap();
        assert_eq!(("id-resolver", "first-resolver"), (&*resolved_by["Query.id"], &*resolved_by["Query.first"]));
    }
}

#[tokio::test]
async fn fields_know_whose_resolver_gave_them() {
    let attributions = Arc::new(Attributions::default());
    let sdl = "extend type Query { text: String foo: Foo }
        type Foo { value: String bar: Bar plain: String } type Bar { value: String }";
    let value = Resolver::new(|call| async move { child(&call.object, "bar")?.json("value") });
    let text = Resolver::new(|call| async move { child(&call.object, "foo")?.json("value") });
    let foo = Resolver::new(|call| async move { Ok(call.new_object("Foo", json!({"plain": "plain"}))) });
    let bar = Resolver::new(|call| async move { Ok(call.new_object("Bar", json!({}))) });
    let runner = module(sdl)
        .field("Query.text", text.named("text").object(required("Query", "foo { value plain }")))
        .field("Query.foo", foo.named("foo"))
        .field("Foo.value", value.named("value").object(required("Foo", "bar { value }")))
        .field("Foo.bar", bar.named("bar"))
        .field("Bar.value", Resolver::value(json!("from the bar")).named("bar-value"))
        .config(|config| config.probe = attributions.probe())
        .engine();
    let expected = json!({"text": "from the bar", "foo": {"plain": "plain"}});
    runner.assert_data("{ text foo { plain } }", expected).await;
    let expected = [
        ("Query.text", "text"),
        ("Query.foo", "foo"),
        ("Foo.value", "value"),
        ("Foo.plain", "foo"),
        ("Foo.bar", "bar"),
        ("Bar.value", "bar-value"),
    ];
    let expected = BTreeMap::from(expected.map(|(field, resolver)| (field.to_owned(), resolver.to_owned())));
    assert_eq!(expected, *attributions.resolved_by.lock().unwrap());
}

/// Writes down when a resolver is called and when it is done, and can replace what it gives with 2.
struct Around {
    name: &'static str,
    log: Log,
    /// The start of the name of the resolvers whose values it replaces.
    replaces: Option<&'static str>,
}
impl Instrumentation for Around {
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        let ResolverCall { metadata, coordinate, path, operation_name } = resolver;
        let what = match (coordinate, path) {
            (Some((type_name, field_name)), Some(path)) => format!("{type_name}.{field_name} at {path}"),
            _ => metadata.name.clone(),
        };
        let what = format!("{what} in {}", operation_name.unwrap_or("no name"));
        async move {
            self.log.lock().unwrap().push(format!("{} starts {what}", self.name));
            let result = call.await;
            let outcome = if result.is_ok() { "completes" } else { "fails" };
            self.log.lock().unwrap().push(format!("{} {outcome} {what}", self.name));
            match self.replaces.is_some_and(|name| what.starts_with(name)) {
                true => Ok(EngineValue::from(json!(2))),
                false => result,
            }
        }
        .boxed()
    }
}

fn ada() -> NodeResolver {
    NodeResolver::new(|selector, context| async move {
        Ok(object(context.full_schema(), "User", json!({"id": selector.id, "name": "Ada"})))
    })
}

#[tokio::test]
async fn resolvers_are_called_within_the_hooks() {
    let log = Log::default();
    let around = |name| Arc::new(Around { name, log: log.clone(), replaces: None }) as Arc<dyn Instrumentation>;
    let instrumentation = ChainedInstrumentation::of(vec![around("outer"), around("inner")]);
    let sdl =
        "extend type Query { number: Int user: User failing: Int } type User implements Node { id: ID! name: String }";
    let runner = module(sdl)
        .value("Query.number", json!(1))
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .field("Query.failing", Resolver::new(|_| async move { Err::<JsonValue, _>(failure("broken")) }))
        .node("User", ada())
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    for (query, what, outcome) in [
        ("query Named { one: number }", "Query.number at /one in Named", "completes"),
        ("{ failing }", "Query.failing at /failing in no name", "fails"),
    ] {
        log.lock().unwrap().clear();
        runner.run(query).await;
        let expected = [
            format!("outer starts {what}"),
            format!("inner starts {what}"),
            format!("inner {outcome} {what}"),
            format!("outer {outcome} {what}"),
        ];
        assert_eq!(expected.as_slice(), *log.lock().unwrap());
    }
    log.lock().unwrap().clear();
    runner.assert_data("{ user { name } }", json!({"user": {"name": "Ada"}})).await;
    assert!(log.lock().unwrap().contains(&"outer completes Node:User in no name".to_owned()));
}

#[tokio::test]
async fn a_hook_can_replace_what_a_resolver_gives() {
    let sdl = "extend type Query { number: Int user: User } type User implements Node { id: ID! name: String }";
    for (replaces, query, expected) in [
        ("Query.number", "{ number }", Ok(json!({"number": 2}))),
        ("Node:User", "{ user { name } }", Err("Expected the instrumentation to return an object")),
    ] {
        let around = Around { name: "a", log: Log::default(), replaces: Some(replaces) };
        let runner = module(sdl)
            .value("Query.number", json!(1))
            .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
            .node("User", ada())
            .config(|config| config.instrumentation = Arc::new(around))
            .engine();
        let result = runner.run(query).await;
        match expected {
            Ok(data) => assert_eq!(json!(data), json!(result.data)),
            Err(message) => assert!(errors(&result)[0].contains(message), "{:?}", result.errors),
        }
    }
}
