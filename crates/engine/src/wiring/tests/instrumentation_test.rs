// Ported from OptimizedChainedInstrumentationTest.kt, TaggedMetricInstrumentationTest.kt,
// FieldExecutionObservabilityFeatureTest.kt and ResolverInstrumentationFeatureContract.kt
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use futures_util::future::FutureExt;
use futures_util::stream::{self, StreamExt};
use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
use serde_json::{json, Value as JsonValue};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::event_source::EventSource;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult, IncrementalExecutionResult};
use crate::api::graphql_error::GraphQLError;
use crate::api::schema_id::SchemaId;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::{Call, ExecuteRequest, Instrumentation, OperationCall, ResolverCall};
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;

type Log = Arc<Mutex<Vec<String>>>;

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
        .config(|config| config.metrics_recorder = Some(Arc::new(recorder)))
        .engine();
    let query = "query Named { user { name } again: user { name } required { name } }";
    let named = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text(query)
        .operation_name("Named")
        .build()
        .unwrap();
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
async fn invented_names_of_operations_do_not_get_metrics_without_end() {
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    let runner = module("extend type Query { a: Int }")
        .value("Query.a", json!(1))
        .config(|config| config.metrics_recorder = Some(Arc::new(recorder)))
        .engine();
    let run = async |name: &str| {
        let input = ExecutionInput::builder()
            .schema_id(SchemaId::Base)
            .operation_text("{ a }")
            .operation_name(name)
            .build()
            .unwrap();
        runner.run_input(input).await
    };
    run(&"x".repeat(1000)).await;
    for number in 0..600 {
        run(&format!("n{number}")).await;
    }
    run("n1").await;
    let recorded = recorded(&snapshotter);
    assert!(recorded.contains("cortenql.execution operation_name=(other) success=false x101"));
    assert!(recorded.contains("cortenql.execution operation_name=n1 success=false x2"));
    assert_eq!(501, recorded.len());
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
        .config(|config| config.metrics_recorder = Some(Arc::new(recorder)))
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
        let object_type = parameters.current_object_engine_result.object_type();
        let field = || format!("{}.{}", object_type.name, parameters.step_info.field_definition().unwrap().name);
        if step == Step::ExecuteField {
            let attribution = parameters.plan.attribution.as_ref().and_then(|attribution| attribution.to_tag_string());
            let attribution = attribution.unwrap_or("none").to_owned();
            self.required_by.lock().unwrap().entry(field()).or_default().push(attribution);
        }
        if step == Step::FetchField {
            let environment = DataFetchingEnvironment::new(parameters, Arc::default()).unwrap();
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

/// Writes down when something starts and how it ends.
struct Around {
    name: &'static str,
    log: Log,
}
impl Around {
    fn log<'a, T: 'a>(&'a self, what: String, call: Call<'a, T>) -> Call<'a, T> {
        async move {
            self.log.lock().unwrap().push(format!("{} starts {what}", self.name));
            let result = call.await;
            let outcome = if result.is_ok() { "completes" } else { "fails" };
            self.log.lock().unwrap().push(format!("{} {outcome} {what}", self.name));
            result
        }
        .boxed()
    }
}
impl Instrumentation for Around {
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        self.log("a request".into(), execute(input))
    }
    fn around_operation<'a>(
        &'a self,
        operation: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        self.log(format!("the {} {}", operation.operation_type, operation.name.unwrap_or("without a name")), call)
    }
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        let ResolverCall { metadata, coordinate, path, operation_name } = resolver;
        let what = match (coordinate, path) {
            (Some(coordinate), Some(path)) => format!("{coordinate} at {path}"),
            _ => metadata.name.clone(),
        };
        self.log(format!("{what} in {}", operation_name.unwrap_or("no name")), call)
    }
}

/// `number` is 1, `failing` fails, and `user` is a node with a name.
fn with_instrumentation(instrumentation: Arc<dyn Instrumentation>) -> Runner {
    let user = NodeResolver::new(|selector, context| async move {
        Ok(object(context.full_schema(), "User", json!({"id": selector.id, "name": "Ada"})))
    });
    let sdl = "extend type Query { number: Int user: User failing: Int }
        type User implements Node { id: ID! name: String }";
    module(sdl)
        .value("Query.number", json!(1))
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .field("Query.failing", Resolver::new(|_| async move { Err::<JsonValue, _>(failure("broken")) }))
        .node("User", user)
        .config(|config| config.instrumentation = instrumentation)
        .engine()
}

#[tokio::test]
async fn the_first_instrumentation_is_around_the_others() {
    let log = Log::default();
    let around = |name| Arc::new(Around { name, log: log.clone() }) as Arc<dyn Instrumentation>;
    let runner = with_instrumentation(ChainedInstrumentation::of(vec![around("outer"), around("inner")]));
    // Each step is within the one before it.
    let cases: [(&str, &[(&str, &str)]); 4] = [
        (
            "query Named { one: number }",
            &[
                ("a request", "completes"),
                ("the query Named", "completes"),
                ("Query.number at /one in Named", "completes"),
            ],
        ),
        (
            "{ failing }",
            &[
                ("a request", "completes"),
                ("the query without a name", "completes"),
                ("Query.failing at /failing in no name", "fails"),
            ],
        ),
        ("{ unknown }", &[("a request", "completes")]),
        ("{", &[("a request", "completes")]),
    ];
    for (query, steps) in cases {
        log.lock().unwrap().clear();
        runner.run(query).await;
        let starts = steps.iter().flat_map(|(what, _)| ["outer", "inner"].map(|name| format!("{name} starts {what}")));
        let ends = steps.iter().rev();
        let ends = ends.flat_map(|(what, end)| ["inner", "outer"].map(|name| format!("{name} {end} {what}")));
        assert_eq!(starts.chain(ends).collect::<Vec<_>>(), *log.lock().unwrap(), "{query}");
    }
    log.lock().unwrap().clear();
    runner.assert_data("{ user { name } }", json!({"user": {"name": "Ada"}})).await;
    assert!(log.lock().unwrap().contains(&"outer completes Node:User in no name".to_owned()));
}

#[tokio::test]
async fn what_a_check_requires_is_at_the_place_of_its_object() {
    let sdl = "extend type Query { all: All } type Cell { owner: String }
        type All { row: [Cell] table: [[Cell]] cube: [[[Cell]]] }";
    let cell = || json!({});
    let all = json!({
        "row": [cell(), cell()],
        "table": [[cell()], [cell(), cell()]],
        "cube": [[[], [cell(), cell()]]],
    });
    let log = Log::default();
    let around: Arc<dyn Instrumentation> = Arc::new(Around { name: "it", log: log.clone() });
    let runner = module(sdl)
        .object("Query.all", all)
        .value("Cell.owner", json!("Ada"))
        .type_checker("Cell", Checker::allowing().requiring("key", required("Cell", "owner")))
        .config(|config| config.instrumentation = around)
        .engine();
    runner.run("{ all { row { __typename } table { __typename } cube { __typename } } }").await;
    let paths = |field: &str| {
        let start = format!("it starts Cell.owner at /all/{field}");
        let log = log.lock().unwrap();
        log.iter().filter_map(|line| line.strip_prefix(&start)?.split('/').next().map(str::to_owned)).collect()
    };
    assert_eq!(BTreeSet::from(["[0]", "[1]"].map(String::from)), paths("row"));
    assert_eq!(BTreeSet::from(["[0][0]", "[1][0]", "[1][1]"].map(String::from)), paths("table"));
    assert_eq!(BTreeSet::from(["[0][1][0]", "[0][1][1]"].map(String::from)), paths("cube"));
}

type AroundRequest = for<'a> fn(ExecutionInput, ExecuteRequest<'a>) -> Call<'a, EngineExecutionResult>;
struct ChangeRequest(AroundRequest);
impl Instrumentation for ChangeRequest {
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        self.0(input, execute)
    }
}

#[tokio::test]
async fn a_request_can_be_changed_or_refused() {
    let other_input =
        Arc::new(ChangeRequest(|_, execute| execute(ExecutionInput::new("{ other: number }", SchemaId::Base))));
    with_instrumentation(other_input).assert_data("{ number }", json!({"other": 1})).await;

    let other_result = Arc::new(ChangeRequest(|input, execute| {
        async move {
            let mut result = execute(input).await?.result().clone();
            result.data.as_mut().unwrap().insert("more".into(), json!(2));
            Ok(EngineExecutionResult::Complete(result))
        }
        .boxed()
    }));
    with_instrumentation(other_result).assert_data("{ number }", json!({"number": 1, "more": 2})).await;

    let refused = with_instrumentation(Arc::new(ChangeRequest(|_, _| async { Err(failure("refused")) }.boxed())));
    let refusal = refused.engine.execute(ExecutionInput::new("{ number }", SchemaId::Base), false).await;
    assert!(refusal.unwrap_err().to_string().contains("refused"));
}

/// Answers without the operation, and gives 2 instead of what the resolvers of this name give.
struct Replace(Option<&'static str>);
impl Instrumentation for Replace {
    fn around_operation<'a>(
        &'a self,
        _: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        match self.0 {
            Some(_) => call,
            None => async { Ok(ExecutionResult::new(Some(Default::default()), vec![])) }.boxed(),
        }
    }
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        let name = resolver.coordinate.map_or(&*resolver.metadata.name, |coordinate| coordinate.field_name);
        match self.0 == Some(name) {
            true => async { Ok(EngineValue::from(json!(2))) }.boxed(),
            false => call,
        }
    }
}

#[tokio::test]
async fn operations_and_values_can_be_replaced() {
    let with = |replaced| with_instrumentation(Arc::new(Replace(replaced)));
    with(None).assert_data("{ number }", json!({})).await;
    with(Some("number")).assert_data("{ number }", json!({"number": 2})).await;
    let result = with(Some("Node:User")).run("{ user { name } }").await;
    assert!(errors(&result)[0].contains("Expected the instrumentation to return an object"), "{:?}", result.errors);
}

/// Executes each operation, and refuses the client the result.
struct RefuseAfterwards;
impl Instrumentation for RefuseAfterwards {
    fn around_operation<'a>(
        &'a self,
        _: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        async move {
            call.await?;
            Ok(ExecutionResult::from_errors(vec![GraphQLError::new("refused")]))
        }
        .boxed()
    }
}

#[tokio::test]
async fn nothing_is_delivered_after_a_refused_operation() {
    let events = || Resolver::new(|_| async { Ok(EventSource::value(stream::pending().boxed())) });
    let runner = module("extend type Query { number: Int } extend type Subscription { count: Int }")
        .value("Query.number", json!(1))
        .field("Subscription.count", events())
        .config(|config| config.instrumentation = Arc::new(RefuseAfterwards))
        .engine();
    for query in ["{ __typename ... @defer { number } }", "subscription { count }"] {
        let result = runner.run_incrementally(query, json!({})).await;
        let EngineExecutionResult::Complete(result) = result else { panic!("{query} goes on") };
        assert_eq!([": refused"], errors(&result)[..], "{query}");
    }
}

/// The updates are a stream, which an instrumentation can follow or change.
#[tokio::test]
async fn deferred_parts_can_be_followed() {
    static SEEN: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    let runner = with_instrumentation(Arc::new(ChangeRequest(|input, execute| {
        async move {
            let EngineExecutionResult::Incremental(mut result) = execute(input).await? else { panic!("not deferred") };
            let (initial, pending) = (std::mem::take(&mut result.initial_result), std::mem::take(&mut result.pending));
            let updates = result.into_updates();
            let updates = updates.inspect(|update| SEEN.lock().unwrap().push(update.as_ref().unwrap().has_next));
            let result = IncrementalExecutionResult::new(initial, pending, true, updates.boxed());
            Ok(EngineExecutionResult::Incremental(result))
        }
        .boxed()
    })));
    let result = runner.run_incrementally("{ number ... @defer { user { name } } }", json!({})).await;
    let EngineExecutionResult::Incremental(result) = result else { panic!("not deferred") };
    assert_eq!(1, result.into_updates().count().await);
    assert_eq!([false], SEEN.lock().unwrap()[..]);
}

/// Gives each request an instrumentation of its own, if it has an operation name.
struct OnlyNamed(Log);
impl Instrumentation for OnlyNamed {
    fn for_request(&self, input: &ExecutionInput) -> Outcome<Option<Arc<dyn Instrumentation>>> {
        Ok(input.operation_name.as_deref().map(|_| Arc::new(Around { name: "own", log: self.0.clone() }) as _))
    }
}

#[tokio::test]
async fn a_request_can_have_an_instrumentation_of_its_own() {
    let log = Log::default();
    let shared = Arc::new(Around { name: "shared", log: log.clone() });
    let runner = with_instrumentation(ChainedInstrumentation::of(vec![Arc::new(OnlyNamed(log.clone())), shared]));
    runner.run("{ __typename }").await;
    assert_eq!("shared starts a request", log.lock().unwrap()[0]);
    log.lock().unwrap().clear();
    let named = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text("query Named { __typename }")
        .operation_name("Named");
    runner.run_input(named.build().unwrap()).await;
    assert_eq!(["own starts a request", "shared starts a request"], log.lock().unwrap()[..2]);
}
