// Ported from OperationCancellationContract.kt. An operation is cancelled by dropping the future of
// `execute`. Code can not cancel the task that it runs on, so there are no tests for that. The tests with
// incremental results are in defer_execution_test.rs.
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql_errors::throwable::Throwable;
use futures_util::future::join_all;
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::harness::*;
use crate::api::error_reporter::Metadata;
use crate::api::execution_result::ExecutionResult;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::api::ExecutionInput;
use crate::runtime::resolvers::exception_handler::CortenQLDataFetcherExceptionHandler;

/// Something that happens once, and can be waited for.
struct Event(Semaphore);
impl Default for Event {
    fn default() -> Self {
        Self(Semaphore::new(0))
    }
}
impl Event {
    fn set(&self) {
        self.0.close();
    }
    fn is_set(&self) -> bool {
        self.0.is_closed()
    }
    async fn wait(&self) {
        assert!(self.0.acquire().await.is_err());
    }
    async fn happens(&self) -> bool {
        timeout(Duration::from_secs(5), self.wait()).await.is_ok()
    }
    async fn happens_soon(&self) -> bool {
        timeout(Duration::from_millis(200), self.wait()).await.is_ok()
    }
}

/// Work of a module that waits until it is released.
#[derive(Default)]
struct Work {
    entered: Event,
    release: Event,
    cancelled: Event,
}
impl Work {
    fn run<T: Send>(self: &Arc<Self>, value: T) -> impl Future<Output = T> + Send + 'static
    where
        T: 'static,
    {
        struct Running(Arc<Work>);
        impl Drop for Running {
            fn drop(&mut self) {
                if !self.0.release.is_set() {
                    self.0.cancelled.set();
                }
            }
        }
        let work = self.clone();
        async move {
            let running = Running(work);
            running.0.entered.set();
            running.0.release.wait().await;
            value
        }
    }
}

/// Runs an operation on a task. It is dropped when the task is aborted.
fn start(runner: &Runner, query: &str) -> JoinHandle<ExecutionResult> {
    let (runner, query) = (runner.clone(), query.to_owned());
    tokio::spawn(async move { runner.run(&query).await })
}
async fn cancel(execution: JoinHandle<ExecutionResult>) {
    execution.abort();
    assert!(execution.await.unwrap_err().is_cancelled());
}

/// Cancels the query while the work is running.
async fn assert_cancels(module: Module, query: &str, work: &Work) {
    let execution = start(&module.engine(), query);
    assert!(work.entered.happens().await, "{query} did not start");
    assert!(!work.cancelled.is_set());
    cancel(execution).await;
    assert!(work.cancelled.happens().await, "{query} was not cancelled");
}

fn waiting(work: &Arc<Work>) -> Resolver {
    let work = work.clone();
    Resolver::new(move |_| {
        let work = work.run(json!(1));
        async move { Ok(work.await) }
    })
}
fn waiting_checker(work: &Arc<Work>) -> Checker {
    let work = work.clone();
    Checker::new_async(move |_, _| {
        let work = work.run(());
        async move {
            let _: () = work.await;
            Ok(())
        }
    })
}
fn waiting_variable(work: &Arc<Work>) -> Required {
    let work = work.clone();
    required("Query", "echo(value: $v)").variables_async(&["v"], None, move |_, _| {
        let work = work.run(json!({"v": 1}));
        async move { Ok(work.await) }
    })
}
fn waiting_batch(work: &Arc<Work>) -> Resolver {
    let work = work.clone();
    Resolver::batch(move |selectors, _| {
        let work = work.run(());
        async move {
            work.await;
            each(selectors, |_| Ok(json!(1).into()))
        }
    })
}

/// A module where everything works. The tests replace one part.
const SITES: &str = "extend type Query { plain: Int checked: Int item: Item echo(value: Int): Int consumer: Int
        guarded: Int batched: Int widget: Widget nested: Int outer: Int }
    type Item { x: Int }
    type Widget implements Node { id: ID! x: Int }";

#[tokio::test]
async fn cancels_every_kind_of_module_code() {
    for (query, change) in [
        ("{ plain }", (|module, work| module.field("Query.plain", waiting(work))) as fn(Module, &Arc<Work>) -> Module),
        ("{ batched }", |module, work| module.field("Query.batched", waiting_batch(work))),
        ("{ checked }", |module, work| {
            module.value("Query.checked", json!(1)).checker("Query.checked", waiting_checker(work))
        }),
        ("{ item { x } }", |module, work| {
            module.object("Query.item", json!({"x": 1})).type_checker("Item", waiting_checker(work))
        }),
        ("{ consumer }", |module, work| {
            let consumer = Resolver::new(|call| async move { call.query.json("echo") });
            module.field("Query.consumer", consumer.query(waiting_variable(work)))
        }),
        ("{ guarded }", |module, work| {
            let checker = Checker::allowing().requiring("echo", waiting_variable(work));
            module.value("Query.guarded", json!(1)).checker("Query.guarded", checker)
        }),
        ("{ widget { x } }", |module, work| {
            let work = work.clone();
            let nodes = NodeResolver::batch(move |_, _| {
                let work = work.run(());
                async move {
                    work.await;
                    Ok(Default::default())
                }
            });
            let widget = Resolver::new(|call| async move { Ok(call.node("Widget", "1")) });
            module.field("Query.widget", widget).node("Widget", nodes)
        }),
    ] {
        let work = Arc::new(Work::default());
        let echo = Resolver::new(|call| async move { call.args.json("value") });
        assert_cancels(change(module(SITES).field("Query.echo", echo), &work), query, &work).await;
    }
}

#[tokio::test]
async fn cancels_all_work_of_an_operation() {
    let works: Vec<_> = (0..5).map(|_| Arc::new(Work::default())).collect();
    let outer = Resolver::new(|call| async move { call.run_query("nested", json!({})).await?.json("nested") });
    let runner = module(SITES)
        .field("Query.plain", waiting(&works[0]))
        .field("Query.batched", waiting_batch(&works[1]))
        .value("Query.checked", json!(1))
        .checker("Query.checked", waiting_checker(&works[2]))
        .object("Query.item", json!({"x": 1}))
        .type_checker("Item", waiting_checker(&works[3]))
        .field("Query.nested", waiting(&works[4]))
        .field("Query.outer", outer)
        .engine();
    let execution = start(&runner, "{ plain batched checked item { x } outer }");
    let entered = join_all(works.iter().map(|work| work.entered.happens())).await;
    assert_eq!(vec![true; 5], entered);
    cancel(execution).await;
    let cancelled = join_all(works.iter().map(|work| work.cancelled.happens())).await;
    assert_eq!(vec![true; 5], cancelled);
}

#[tokio::test]
async fn cancelling_one_operation_leaves_another_running() {
    for type_name in ["Query", "Mutation"] {
        let works: Vec<_> = (0..2).map(|_| Arc::new(Work::default())).collect();
        let callers: Vec<_> = (0..2).map(|_| Arc::new(Work::default())).collect();
        let (nested_works, outer_works) = (works.clone(), callers.clone());
        let nested = Resolver::new(move |call: Call| {
            let work = nested_works[call.args.int("id").unwrap() as usize].clone();
            async move { Ok(work.run(json!("done")).await) }
        });
        let outer = Resolver::new(move |call: Call| {
            let id = call.args.int("id").unwrap();
            // Notices when the resolver itself is dropped.
            let caller = outer_works[id as usize].clone();
            async move {
                let selections = format!("nested(id: {id})");
                let waiting = caller.run(());
                let result = async {
                    match type_name {
                        "Query" => call.run_query(&selections, json!({})).await,
                        _ => call.run_mutation(&selections, json!({})).await,
                    }
                };
                let (result, ()) = futures_util::future::join(
                    async {
                        let result = result.await;
                        caller.release.set();
                        result
                    },
                    waiting,
                )
                .await;
                result?.json("nested")
            }
        });
        let sdl = format!(
            "extend type Query {{ outer(id: Int): String }} extend type {type_name} {{ nested(id: Int): String }}"
        );
        let runner = module(&sdl).field(&format!("{type_name}.nested"), nested).field("Query.outer", outer).engine();
        let executions = [start(&runner, "{ outer(id: 0) }"), start(&runner, "{ outer(id: 1) }")];
        assert!(works[0].entered.happens().await && works[1].entered.happens().await);
        let [cancelled, survivor] = executions;
        cancel(cancelled).await;
        assert!(works[0].cancelled.happens().await && callers[0].cancelled.happens().await);
        assert!(!works[1].cancelled.is_set() && !survivor.is_finished());
        works[1].release.set();
        let result = survivor.await.unwrap();
        assert_eq!((json!({"outer": "done"}), vec![]), (data(&result), errors(&result)));
    }
}

#[tokio::test]
async fn cancels_a_mutation_after_a_field_has_failed() {
    let work = Arc::new(Work::default());
    let module = module("extend type Mutation { failed: Int later: Int! }")
        .field("Mutation.failed", Resolver::new(|_| async { Err::<Value, _>(failure("failed")) }))
        .field("Mutation.later", waiting(&work));
    assert_cancels(module, "mutation { failed later }", &work).await;
}

#[tokio::test]
async fn finished_mutations_are_not_undone() {
    let (work, effects) = (Arc::new(Work::default()), Arc::new(Mutex::new(Vec::new())));
    let (first, second, waiting) = (effects.clone(), effects.clone(), work.clone());
    let module = module("extend type Mutation { first: Int second: Int }")
        .field(
            "Mutation.first",
            Resolver::new(move |_| {
                first.lock().unwrap().push("first");
                async { Ok(json!(1)) }
            }),
        )
        .field(
            "Mutation.second",
            Resolver::new(move |_| {
                let (second, waiting) = (second.clone(), waiting.run(json!(2)));
                async move {
                    let value = waiting.await;
                    second.lock().unwrap().push("second");
                    Ok(value)
                }
            }),
        );
    assert_cancels(module, "mutation { first second }", &work).await;
    assert_eq!(vec!["first"], *effects.lock().unwrap());
}

#[tokio::test]
async fn what_waits_for_cancelled_work_never_starts() {
    for is_batch in [false, true] {
        let (work, started) = (Arc::new(Work::default()), Arc::new(Event::default()));
        let entered = started.clone();
        let dependent = match is_batch {
            true => Resolver::batch(move |selectors, _| {
                let entered = entered.clone();
                async move {
                    (selectors[0].sync_query_value_getter)().await?;
                    entered.set();
                    each(selectors, |_| Ok(json!(1).into()))
                }
            }),
            false => Resolver::new(move |_| {
                entered.set();
                async { Ok(json!(1)) }
            }),
        };
        let module = module("extend type Query { dependency: Int dependent: Int }")
            .field("Query.dependency", waiting(&work))
            .field("Query.dependent", dependent.query(required("Query", "dependency")));
        assert_cancels(module, "{ dependent }", &work).await;
        assert!(!started.happens_soon().await);
    }
}

/// Batches wait until no other work is running, so the blocker delays the batch.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_batch_that_waits_is_never_dispatched_after_cancellation() {
    for cancels in [true, false] {
        let [blocking, batched] = [(); 2].map(|()| Arc::new(Event::default()));
        let (release, released) = std::sync::mpsc::channel();
        let (released, entered, dispatched) = (Mutex::new(released), blocking.clone(), batched.clone());
        let blocker = Resolver::new(move |_| {
            entered.set();
            released.lock().unwrap().recv_timeout(Duration::from_secs(5)).unwrap();
            async { Ok(json!(1)) }
        });
        let batch = Resolver::batch(move |selectors, _| {
            dispatched.set();
            async move { each(selectors, |_| Ok(json!(2).into())) }
        });
        let runner = module("extend type Query { batched: Int blocker: Int }")
            .field("Query.batched", batch)
            .field("Query.blocker", blocker)
            .engine();
        let execution = start(&runner, "{ batched blocker }");
        assert!(blocking.happens().await);
        assert!(!batched.happens_soon().await, "dispatched while other work was running");
        if cancels {
            // The task is dropped on another thread. The operation is only cancelled after that.
            cancel(execution).await;
            release.send(()).unwrap();
            assert!(!batched.happens_soon().await, "dispatched after the operation was cancelled");
        } else {
            release.send(()).unwrap();
            assert_eq!(json!({"batched": 2, "blocker": 1}), data(&execution.await.unwrap()));
        }
    }
}

#[tokio::test]
async fn tasks_of_the_module_keep_running() {
    let (work, own) = (Arc::new(Work::default()), Arc::new(Work::default()));
    let task = Arc::new(Mutex::new(None));
    let (waiting, launched, handle) = (work.clone(), own.clone(), task.clone());
    let resolver = Resolver::new(move |_| {
        *handle.lock().unwrap() = Some(tokio::spawn(launched.run("finished")));
        let work = waiting.run(json!(1));
        async move { Ok(work.await) }
    });
    assert_cancels(module("extend type Query { test: Int }").field("Query.test", resolver), "{ test }", &work).await;
    own.release.set();
    let task = task.lock().unwrap().take().unwrap();
    assert_eq!("finished", task.await.unwrap());
}

/// Mutations that a resolver runs are serial, also if it stops waiting for one of them.
#[tokio::test]
async fn a_dropped_mutation_ends_before_the_next_one_starts() {
    let first = Arc::new(Work::default());
    let (waiting_first, stopped) = (first.clone(), first.clone());
    let second = Resolver::new(move |_| {
        let first_has_stopped = stopped.cancelled.is_set();
        async move { Ok(json!(first_has_stopped)) }
    });
    let outer = Resolver::new(move |call: Call| {
        let first = waiting_first.clone();
        async move {
            tokio::select! {
                _ = call.run_mutation("first", json!({})) => panic!("the first mutation never ends"),
                _ = first.entered.wait() => {}
            }
            call.run_mutation("second", json!({})).await?.json("second")
        }
    });
    let runner = module("extend type Query { outer: Boolean } extend type Mutation { first: Int second: Boolean }")
        .field("Mutation.first", waiting(&first))
        .field("Mutation.second", second)
        .field("Query.outer", outer)
        .engine();
    runner.assert_data("{ outer }", json!({"outer": true})).await;
}

/// Ported from NestedCancellationReportTest.kt. The fields of a query that nobody waits for anymore stop, and
/// are not reported as failures.
#[tokio::test]
async fn a_resolver_stops_waiting_for_its_query() {
    let sdl = "extend type Query { outer: Int plain: Int item: Item widget: Widget }
        type Item { x: Int }
        type Widget implements Node { id: ID! x: Int }";
    for (query, work_at) in [("plain", "Query.plain"), ("item { x }", "Item.x"), ("widget { x }", "Widget.x")] {
        let work = Arc::new(Work::default());
        let seen = work.clone();
        let outer = Resolver::new(move |call: Call| {
            let work = seen.clone();
            async move {
                tokio::select! {
                    _ = call.run_query(query, json!({})) => panic!("the query never ends"),
                    _ = work.entered.wait() => {}
                }
                // The request goes on, so that a failure could still be reported.
                assert!(work.cancelled.happens().await);
                tokio::task::yield_now().await;
                Ok(json!(1))
            }
        });
        let reports = Arc::new(Mutex::new(Vec::new()));
        let reported = reports.clone();
        let report = move |failure: &Throwable, _: &str, metadata: &Metadata| {
            reported.lock().unwrap().push(format!("{:?}: {failure}", metadata.field_name));
        };
        let handler = CortenQLDataFetcherExceptionHandler {
            error_reporter: Arc::new(report),
            error_builder: Arc::new(NoopResolverErrorBuilder),
        };
        let widget =
            NodeResolver::new(|_, context| async move { Ok(object(context.full_schema(), "Widget", json!({}))) });
        let runner = module(sdl)
            .object("Query.item", json!({}))
            .field("Query.widget", Resolver::new(|call: Call| async move { Ok(call.node("Widget", "1")) }))
            .node("Widget", widget)
            .field("Query.outer", outer)
            .field(work_at, waiting(&work))
            .config(move |config| config.data_fetcher_exception_handler = Arc::new(handler))
            .engine();
        runner.assert_data("{ outer }", json!({"outer": 1})).await;
        assert!(reports.lock().unwrap().is_empty(), "{query}: {reports:?}");
    }
}

#[tokio::test]
async fn an_operation_that_is_never_polled_does_nothing() {
    let work = Arc::new(Work::default());
    let runner = module("extend type Query { test: Int }").field("Query.test", waiting(&work)).engine();
    drop(runner.engine.execute(ExecutionInput::new("{ test }"), false));
    assert!(!work.entered.happens_soon().await);
}

/// A resolver gives up its query while the batch in it runs. Others still get what they need of that batch.
#[tokio::test]
async fn a_batch_goes_on_without_the_caller_that_was_first() {
    let sdl = "extend type Query { hasGivenUp: Boolean slow: Int foo(id: ID!): Foo later(id: ID!): Foo }
        type Foo implements Node { id: ID! x: Int }";
    let foos = || {
        NodeResolver::batch(|selectors, context| async move {
            let slow = execute_selections(&context, "Query", "slow", json!({})).await?.int("slow")?;
            each(selectors, |_| Ok(object(context.full_schema(), "Foo", json!({ "x": slow })) as _))
        })
    };
    // The other one has a key of its own, or shares the one of the query.
    for id in [2, 1] {
        let has_given_up = Arc::new(Event::default());
        let release = has_given_up.clone();
        let give_up = Resolver::new(move |call| {
            let release = release.clone();
            async move {
                let query = call.run_query("foo(id: 1) { x }", json!({}));
                let result = timeout(Duration::from_millis(20), query).await;
                release.set();
                Ok(json!(result.is_err()))
            }
        });
        let slow = Resolver::new(move |_| {
            let has_given_up = has_given_up.clone();
            async move {
                has_given_up.wait().await;
                Ok(json!(7))
            }
        });
        // Late enough to be second in the batch.
        let later = Resolver::new(|call| async move {
            for _ in 0..10 {
                tokio::task::yield_now().await;
            }
            Ok(call.node("Foo", &call.args.text("id")?))
        });
        let engine = module(sdl)
            .field("Query.hasGivenUp", give_up)
            .field("Query.slow", slow)
            .field("Query.foo", Resolver::new(|call| async move { Ok(call.node("Foo", &call.args.text("id")?)) }))
            .field("Query.later", later)
            .node("Foo", foos())
            .engine();
        let query = format!("{{ hasGivenUp later(id: {id}) {{ x }} }}");
        engine.assert_data(&query, json!({ "hasGivenUp": true, "later": { "x": 7 } })).await;
    }
}
