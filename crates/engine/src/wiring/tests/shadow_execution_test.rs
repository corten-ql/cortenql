// Ported from ShadowFieldExecutionTest.kt
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use cortenql_errors::throwable::Throwable;
use serde_json::json;
use tokio::sync::Notify;

use super::harness::*;
use crate::api::engine_value::{EngineValue, ParentManagedValue, StandardResolutionValue};
use crate::api::graphql_error::GraphQLError;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::api::shadow_field_execution::{ShadowFieldExecutionComparison, ShadowFieldExecutionResults, ShadowOutcome};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::chained::ChainedInstrumentation;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::resolvers::data_fetcher::DataFetcherResult;

/// Asks for a second execution of one field.
struct Comparing<F> {
    coordinate: &'static str,
    compare: Arc<F>,
}
impl<F> Instrumentation for Comparing<F>
where
    F: Fn(&ShadowFieldExecutionResults) -> Outcome<()> + Send + Sync + 'static,
{
    fn request_shadow_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Option<Arc<dyn ShadowFieldExecutionComparison>>> {
        let step = &parameters.step_info;
        let coordinate = format!("{}.{}", step.object_type()?.name, step.field_definition()?.name);
        let comparison: Arc<dyn ShadowFieldExecutionComparison> = self.compare.clone();
        Ok((coordinate == self.coordinate).then_some(comparison))
    }
}

/// What was compared. The field `Query.compared` waits for it.
#[derive(Clone, Default)]
struct Compared(Arc<(Mutex<Vec<ShadowFieldExecutionResults>>, Notify)>);
impl Compared {
    fn count(&self) -> usize {
        self.0 .0.lock().unwrap().len()
    }
    fn one(&self) -> (ShadowOutcome, ShadowOutcome) {
        let results = self.0 .0.lock().unwrap();
        let [results] = &results[..] else { panic!("compared {} times", results.len()) };
        (results.production.clone(), results.shadow.clone())
    }
    fn instrumentation(&self, coordinate: &'static str) -> Arc<dyn Instrumentation> {
        let compared = self.clone();
        let compare = move |results: &ShadowFieldExecutionResults| {
            let results =
                ShadowFieldExecutionResults { production: results.production.clone(), shadow: results.shadow.clone() };
            compared.0 .0.lock().unwrap().push(results);
            compared.0 .1.notify_one();
            Ok(())
        };
        Arc::new(Comparing { coordinate, compare: Arc::new(compare) })
    }
    fn wait(&self) -> Resolver {
        let compared = self.clone();
        Resolver::new(move |_| {
            let compared = compared.clone();
            async move {
                compared.0 .1.notified().await;
                Ok(json!(true))
            }
        })
    }
}

fn counted(calls: &Arc<AtomicUsize>, value: &'static str) -> Resolver {
    let calls = calls.clone();
    Resolver::new(move |_| {
        calls.fetch_add(1, SeqCst);
        async move { Ok(json!(value)) }
    })
}

#[tokio::test]
async fn mutations_and_subscriptions_run_once() {
    for (sdl, coordinate, query) in [
        ("extend type Mutation { update: String! }", "Mutation.update", "mutation { update }"),
        ("extend type Subscription { update: String! }", "Subscription.update", "subscription { update }"),
        (
            "extend type Mutation { namespace: MutationNamespace }
             type MutationNamespace @namespaceType { update: String! }",
            "MutationNamespace.update",
            "mutation { namespace { update } }",
        ),
    ] {
        let (calls, compared) = (Arc::new(AtomicUsize::new(0)), Compared::default());
        let runner = module(&format!("extend type Query {{ unused: String }} {sdl}"))
            .field(coordinate, counted(&calls, "updated"))
            .config(|config| config.instrumentation = compared.instrumentation(coordinate))
            .engine();
        let update = json!({"update": "updated"});
        let expected = if query.contains("namespace") { json!({"namespace": update}) } else { update };
        runner.assert_data(query, expected).await;
        assert_eq!((1, 0), (calls.load(SeqCst), compared.count()), "{query}");
    }
}

#[tokio::test]
async fn fields_below_a_mutation_run_again() {
    let (calls, compared) = (Arc::new(AtomicUsize::new(0)), Compared::default());
    let sdl = "extend type Query { unused: String } extend type Mutation { update: Result! compared: Boolean! }
        type Result { value: String! }";
    let runner = module(sdl)
        .field("Mutation.compared", compared.wait())
        .object("Mutation.update", json!({}))
        .field("Result.value", counted(&calls, "updated"))
        .config(|config| config.instrumentation = compared.instrumentation("Result.value"))
        .engine();
    let expected = json!({"update": {"value": "updated"}, "compared": true});
    runner.assert_data("mutation { update { value } compared }", expected).await;
    assert_eq!((2, 1), (calls.load(SeqCst), compared.count()));
}

#[tokio::test]
async fn data_and_errors_are_compared() {
    let compared = Compared::default();
    let value = DataFetcherResult {
        data: json!("resolved").into(),
        errors: vec![GraphQLError::new("warning")],
        ..DataFetcherResult::default()
    };
    let runner = module("extend type Query { value: String compared: Boolean! }")
        .field("Query.compared", compared.wait())
        .value("Query.value", value)
        .config(|config| config.instrumentation = compared.instrumentation("Query.value"))
        .engine();
    let result = runner.run("{ value compared }").await;
    // The errors of the second execution are not in the response.
    assert_eq!(vec![": warning"], errors(&result));
    let (production, shadow) = compared.one();
    for outcome in [production, shadow] {
        assert_eq!(Some(json!("resolved")), outcome.raw_value.unwrap().to_json());
        assert_eq!(vec!["warning"], outcome.graphql_errors.iter().map(|e| e.message.as_str()).collect::<Vec<_>>());
    }
}

/// The fields that a parent manages are read from it, and their resolvers do not run. This is also
/// so for the second execution.
#[tokio::test]
async fn parent_managed_fields() {
    let sdl = "extend type Query { holder: Holder! compared: Boolean! }
        type Holder { value: Result! resolverInput: String! checkerInput: String! } type Result { text: String! }";
    let (calls, nested, compared) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), Compared::default());
    let checked = Arc::new(Mutex::new(Vec::new()));
    let inputs = checked.clone();
    let checker = Checker::new(move |_, data| {
        inputs.lock().unwrap().push(data["data"].text("checkerInput")?);
        Ok(())
    });
    let holder = Resolver::new(|call| async move {
        let fields = json!({"resolverInput": "resolver", "checkerInput": "checker", "value": {"text": "managed"}});
        Ok(EngineValue::ParentManaged(ParentManagedValue::new(call.new_object("Holder", fields))?))
    });
    let count = calls.clone();
    let resolver = Resolver::new(move |call| {
        count.fetch_add(1, SeqCst);
        async move {
            let result = call.new_object("Result", json!({"text": "resolved"}));
            Ok(EngineValue::StandardResolution(StandardResolutionValue::new(result)?))
        }
    });
    let runner = module(sdl)
        .field("Query.compared", compared.wait())
        .field("Query.holder", holder)
        .field("Holder.value", resolver.object(required("Holder", "resolverInput").disabled()))
        .checker("Holder.value", checker.requiring("data", required("Holder", "checkerInput")))
        .field("Result.text", counted(&nested, "unexpected"))
        .config(|config| config.instrumentation = compared.instrumentation("Holder.value"))
        .engine();
    let expected = json!({"holder": {"value": {"text": "managed"}}, "compared": true});
    runner.assert_data("{ holder { value { text } } compared }", expected).await;
    let (production, shadow) = compared.one();
    for outcome in [production, shadow] {
        let EngineValue::Object(value) = outcome.raw_value.unwrap() else { panic!("not an object") };
        assert_eq!("managed", sync(&value).unwrap().text("text").unwrap());
    }
    assert_eq!((0, 0), (calls.load(SeqCst), nested.load(SeqCst)));
    // The comparison does not wait for the second check, so that one may have been cancelled.
    let checked = checked.lock().unwrap();
    assert!((1..=2).contains(&checked.len()) && checked.iter().all(|input| input == "checker"), "{checked:?}");
}

/// The resolver gets the fields that it requires, also if their plan is turned off. Each execution
/// fetches them for itself.
#[tokio::test]
async fn required_fields_are_fetched_again() {
    let (calls, inputs, compared) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), Compared::default());
    let sdl = "extend type Query { user: User compared: Boolean! } type User { name: String value: String }";
    let count = calls.clone();
    let value = Resolver::new(move |call| {
        let is_second = count.fetch_add(1, SeqCst) == 1;
        async move { Ok(json!(format!("{} {is_second}", call.object.text("name")?))) }
    });
    let runner = module(sdl)
        .field("Query.compared", compared.wait())
        .object("Query.user", json!({}))
        .field("User.name", counted(&inputs, "Ada"))
        .field("User.value", value.object(required("User", "name")))
        .config(|config| config.instrumentation = compared.instrumentation("User.value"))
        .engine();
    runner.run("{ user { value } compared }").await;
    let (production, shadow) = compared.one();
    let mut values = [production, shadow].map(|outcome| outcome.raw_value.unwrap().to_json().unwrap().to_string());
    values.sort();
    assert_eq!([r#""Ada false""#, r#""Ada true""#], values);
    assert_eq!(2, inputs.load(SeqCst));
}

#[tokio::test]
async fn disabled_plans_run_for_the_second_execution() {
    let compared = Compared::default();
    let value = Resolver::new(|call| async move { call.object.json("name") });
    let runner = module("extend type Query { name: String value: String compared: Boolean! }")
        .field("Query.compared", compared.wait())
        .value("Query.name", json!("Ada"))
        .field("Query.value", value.object(required("Query", "name").disabled()))
        .config(|config| config.instrumentation = compared.instrumentation("Query.value"))
        .engine();
    // The client asks for the name, so that the first execution has it too.
    runner.run("{ name value compared }").await;
    let (production, shadow) = compared.one();
    for outcome in [production, shadow] {
        assert_eq!(Some(json!("Ada")), outcome.raw_value.unwrap().to_json());
    }
}

#[tokio::test]
async fn parent_fields_are_not_supported() {
    let compared = Compared::default();
    let name = Resolver::new(|call| async move { child(&call.object, "parent")?.json("name") });
    let sdl = "extend type Query { company: Company! compared: Boolean! }
        type Company { name: String! user: User! } type User { parent: Company @parent companyName: String! }";
    let runner = module(sdl)
        .field("Query.compared", compared.wait())
        .object("Query.company", json!({"name": "Airbnb"}))
        .object("Company.user", json!({}))
        .field("User.companyName", name.object(required("User", "parent { name }")))
        .config(|config| config.instrumentation = compared.instrumentation("User.companyName"))
        .engine();
    let expected = json!({"company": {"user": {"companyName": "Airbnb"}}, "compared": true});
    runner.assert_data("{ company { user { companyName } } compared }", expected).await;
    let (production, shadow) = compared.one();
    assert_eq!(Some(json!("Airbnb")), production.raw_value.unwrap().to_json());
    let failure = shadow.raw_value.unwrap_err();
    let message = "@parent fields are not supported during shadow field execution";
    let mut causes = std::iter::successors(Some(&failure), |failure| failure.throwable_cause());
    assert!(causes.any(|cause| (**cause).to_string() == message), "{failure:?}");
}

#[tokio::test]
async fn fields_without_a_resolver_cannot_run_again() {
    let compared = Compared::default();
    let runner = module("extend type Query { user: User compared: Boolean! } type User { name: String }")
        .field("Query.compared", compared.wait())
        .object("Query.user", json!({"name": "Ada"}))
        .config(|config| config.instrumentation = compared.instrumentation("User.name"))
        .engine();
    runner.assert_data("{ user { name } compared }", json!({"user": {"name": "Ada"}, "compared": true})).await;
    let failure = compared.one().1.raw_value.unwrap_err();
    assert_eq!("No registered field resolver exists for User.name", (*failure).to_string());
}

#[tokio::test]
async fn the_response_does_not_wait_and_ends_the_second_execution() {
    let (calls, compared) = (Arc::new(AtomicUsize::new(0)), Compared::default());
    let count = calls.clone();
    let value = Resolver::new(move |_| {
        let is_second = count.fetch_add(1, SeqCst) == 1;
        async move {
            if is_second {
                std::future::pending::<()>().await;
            }
            Ok(json!("production"))
        }
    });
    let runner = module("extend type Query { value: String! }")
        .field("Query.value", value)
        .config(|config| config.instrumentation = compared.instrumentation("Query.value"))
        .engine();
    runner.assert_data("{ value }", json!({"value": "production"})).await;
    assert_eq!(0, compared.count());
}

/// Fails every request for a comparison.
struct Refusing(Throwable);
impl Instrumentation for Refusing {
    fn request_shadow_field_execution(
        &self,
        _: &ExecutionParameters,
    ) -> Outcome<Option<Arc<dyn ShadowFieldExecutionComparison>>> {
        Err(self.0.clone())
    }
}

#[tokio::test]
async fn failed_requests_are_ignored() {
    let runner = module("extend type Query { value: String! }")
        .value("Query.value", json!("production"))
        .config(|config| config.instrumentation = Arc::new(Refusing(failure("request failed"))))
        .engine();
    runner.assert_data("{ value }", json!({"value": "production"})).await;
}

#[tokio::test]
async fn chained_comparisons_share_one_execution() {
    let calls = Arc::new(AtomicUsize::new(0));
    let [first, second, other] = [(); 3].map(|()| Compared::default());
    let chained = ChainedInstrumentation::of(vec![
        first.instrumentation("Query.value"),
        other.instrumentation("Query.compared"),
        second.instrumentation("Query.value"),
    ]);
    let runner = module("extend type Query { value: String! compared: Boolean! }")
        .field("Query.value", counted(&calls, "production"))
        .field("Query.compared", second.wait())
        .config(|config| config.instrumentation = chained)
        .engine();
    runner.run("{ value compared }").await;
    assert_eq!((2, 1, 1), (calls.load(SeqCst), first.count(), second.count()));
}

/// Only the second execution of `value` requires the item and resolves it. It ends before `late` reads the item.
#[tokio::test]
async fn references_outlive_the_second_execution() {
    let sdl = "extend type Query { holder: Holder target: Item }
        type Holder { item: Item value: String late: String } type Item { name: String }";
    let holder = Resolver::new(|call| async move {
        let holder_type = call.context.full_schema().schema().get_object("Holder").unwrap().clone();
        let mut holder = EngineObjectDataBuilder::from(holder_type);
        holder.put("item", call.root_field("Item", "target", json!({})));
        Ok(EngineValue::from(holder.build()))
    });
    let compared = Compared::default();
    let ready = compared.clone();
    let after_comparison =
        required("Holder", "item @include(if: $ready) { name }").variables_async(&["ready"], None, move |_, _| {
            let ready = ready.clone();
            async move {
                ready.0 .1.notified().await;
                // The plan and the resolver both wait.
                ready.0 .1.notify_one();
                Ok(json!({"ready": true}))
            }
        });
    let late = Resolver::new(|call| async move { child(&call.object, "item")?.json("name") });
    let calls = AtomicUsize::new(0);
    // Each execution resolves the variable twice: for the plan and for what the resolver gets.
    let only_second = required("Holder", "item @include(if: $second) { name }")
        .variables(&["second"], move |_| Ok(json!({"second": calls.fetch_add(1, SeqCst) >= 2})));
    let runner = module(sdl)
        .field("Query.holder", holder)
        .object("Query.target", json!({"name": "Ada"}))
        .field("Holder.value", Resolver::value(json!("x")).object(only_second))
        .field("Holder.late", late.object(after_comparison))
        .config(|config| config.instrumentation = compared.instrumentation("Holder.value"))
        .engine();
    runner.assert_data("{ holder { value late } }", json!({"holder": {"value": "x", "late": "Ada"}})).await;
}

/// Keeps the errors about second executions, for all tests in this process.
struct Logged(Mutex<Vec<String>>, Notify);
static LOGGED: Logged = Logged(Mutex::new(Vec::new()), Notify::const_new());
impl log::Log for Logged {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() == log::Level::Error
    }
    fn log(&self, record: &log::Record) {
        let message = record.args().to_string();
        if self.enabled(record.metadata()) && message.starts_with("Unexpected failure while executing shadow field") {
            self.0.lock().unwrap().push(message);
            self.1.notify_waiters();
        }
    }
    fn flush(&self) {}
}
impl Logged {
    fn install() {
        static INSTALL: Once = Once::new();
        INSTALL.call_once(|| {
            log::set_logger(&LOGGED).unwrap();
            log::set_max_level(log::LevelFilter::Error);
        });
    }
    fn count(&self, text: &str) -> usize {
        self.0.lock().unwrap().iter().filter(|message| message.contains(text)).count()
    }
    async fn wait(&self, text: &str) {
        let wait = async {
            loop {
                let notified = self.1.notified();
                if self.count(text) > 0 {
                    return;
                }
                let _ = tokio::time::timeout(Duration::from_millis(50), notified).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), wait).await.expect("nothing was logged");
    }
}

/// A resolver that gives true when there is such an error.
fn wait_for_log(text: &'static str) -> Resolver {
    Resolver::new(move |_| async move {
        LOGGED.wait(text).await;
        Ok(json!(true))
    })
}

/// The engine makes a failure of a panic in a resolver. Upstream, an error like that ends the second
/// execution without a comparison.
#[tokio::test]
async fn panics_of_resolvers_are_compared() {
    for waits in [false, true] {
        let (calls, compared) = (Arc::new(AtomicUsize::new(0)), Compared::default());
        let count = calls.clone();
        let value = Resolver::new(move |_| {
            let is_second = count.fetch_add(1, SeqCst) == 1;
            async move {
                if is_second && waits {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                assert!(!is_second, "a bug in the new resolver");
                Ok(json!("production"))
            }
        });
        let runner = module("extend type Query { value: String compared: Boolean! }")
            .field("Query.value", value)
            .field("Query.compared", compared.wait())
            .config(|config| config.instrumentation = compared.instrumentation("Query.value"))
            .engine();
        runner.assert_data("{ value compared }", json!({"value": "production", "compared": true})).await;
        let (production, shadow) = compared.one();
        assert!(production.raw_value.is_ok());
        let failure = format!("{:?}", shadow.raw_value.unwrap_err());
        assert!(failure.contains("a bug in the new resolver"), "{failure}");
        assert_eq!(2, calls.load(SeqCst));
    }
}

#[tokio::test]
async fn failures_of_comparisons_do_not_reach_the_response() {
    Logged::install();
    for (kind, logged) in [("failure", 0), ("cancellation", 0), ("panic", 1)] {
        let calls = Arc::new((AtomicUsize::new(0), Notify::new()));
        let compared = calls.clone();
        let compare = move |_: &ShadowFieldExecutionResults| {
            compared.0.fetch_add(1, SeqCst);
            compared.1.notify_one();
            match kind {
                "failure" => Err(failure("comparison failed")),
                "cancellation" => Err(crate::deferred::job::cancellation("comparison cancelled")),
                _ => panic!("a bug in the comparison"),
            }
        };
        let done = match logged {
            0 => {
                let calls = calls.clone();
                Resolver::new(move |_| {
                    let calls = calls.clone();
                    async move {
                        calls.1.notified().await;
                        Ok(json!(true))
                    }
                })
            }
            _ => wait_for_log("/panic"),
        };
        let runner = module("extend type Query { failure: String cancellation: String panic: String done: Boolean! }")
            .value("Query.failure", json!("production"))
            .value("Query.cancellation", json!("production"))
            .value("Query.panic", json!("production"))
            .field("Query.done", done)
            .config(|config| {
                let coordinate = ["Query.failure", "Query.cancellation", "Query.panic"];
                let coordinate = coordinate.into_iter().find(|coordinate| coordinate.ends_with(kind)).unwrap();
                config.instrumentation = Arc::new(Comparing { coordinate, compare: Arc::new(compare) });
            })
            .engine();
        runner.assert_data(&format!("{{ {kind} done }}"), json!({kind: "production", "done": true})).await;
        assert_eq!((1, logged), (calls.0.load(SeqCst), LOGGED.count(&format!("/{kind}"))), "{kind}");
    }
}
