// Ported from OptimizedChainedInstrumentationTest.kt, ConditionallyEnabledInstrumentationTest.kt,
// TaggedMetricInstrumentationTest.kt, ExecutionInstrumentationContract.kt,
// FetchObjectInstrumentationFeatureTest.kt, FieldExecutionObservabilityFeatureTest.kt and
// ResolverInstrumentationFeatureContract.kt
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use futures_util::future::FutureExt;
use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
use serde_json::{json, Value as JsonValue};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::{Call, Instrumentation, ResolverCall};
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
