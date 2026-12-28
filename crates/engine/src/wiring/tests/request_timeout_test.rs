//! What a client gets if a request takes too long, and that its work stops.
use std::future::pending;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use serde_json::{json, Value};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::event_source::EventSource;
use crate::api::execution_result::EngineExecutionResult;

const SDL: &str = "extend type Query { quick: Int slow: Int item: Item }
    type Item { quick: Int slow: Int }
    extend type Mutation { slow: Int }
    extend type Subscription { count: Int late: Int }";
const TOO_LONG: &str = ": The request took too long.";

/// Counts the resolvers that were dropped before they were done.
struct Running(Arc<AtomicUsize>);
impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_add(1, SeqCst);
    }
}

/// The fields called `slow` never have a value.
fn runner(timeout: impl Into<Option<Duration>>) -> (Runner, Arc<AtomicUsize>) {
    let (timeout, stopped) = (timeout.into(), Arc::new(AtomicUsize::new(0)));
    let never = || {
        let stopped = stopped.clone();
        Resolver::new(move |_| {
            let running = Running(stopped.clone());
            async move {
                let _running = running;
                pending::<Outcome<EngineValue>>().await
            }
        })
    };
    let runner = module(SDL)
        .value("Query.quick", json!(1))
        .object("Query.item", json!({ "quick": 1 }))
        .field("Query.slow", never())
        .field("Item.slow", never())
        .field("Mutation.slow", never())
        .field("Subscription.late", never())
        .field(
            "Subscription.count",
            Resolver::new(|_| async {
                Ok(EventSource::value(stream::iter([1, 2, 3]).map(|it| Ok(json!(it).into())).boxed()))
            }),
        )
        // The second event is never allowed.
        .checker(
            "Subscription.count",
            Checker::new_async({
                let events = Arc::new(AtomicUsize::new(0));
                move |_, _| {
                    let event = events.fetch_add(1, SeqCst);
                    async move {
                        if event == 2 {
                            pending().await
                        } else {
                            Ok(())
                        }
                    }
                }
            }),
        )
        .config(|it| it.request_timeout = timeout)
        .engine();
    (runner, stopped)
}

const SHORT: Duration = Duration::from_millis(100);

#[tokio::test]
async fn a_request_that_takes_too_long_is_stopped() {
    for query in ["{ quick slow }", "mutation { slow }", "query Named { item { slow } }"] {
        let (runner, stopped) = runner(SHORT);
        let result = runner.run(query).await;
        assert_eq!((Value::Null, vec![TOO_LONG.to_owned()]), (data(&result), errors(&result)), "{query}");
        // The operation ran, and a mutation may have changed something.
        assert!(result.is_data_present, "{query}");
        assert_eq!(1, stopped.load(SeqCst), "{query}");
        runner.assert_data("{ quick }", json!({"quick": 1})).await;
    }
}

#[tokio::test]
async fn the_limit_can_be_turned_off() {
    let (runner, stopped) = runner(None);
    let request = runner.run("{ slow }");
    assert!(tokio::time::timeout(SHORT, request).await.is_err());
    assert_eq!(1, stopped.load(SeqCst));
}

/// The client has the first part already. The updates must not just end, that would look like a complete answer.
#[tokio::test]
async fn deferred_parts_have_the_same_time() {
    let (runner, stopped) = runner(SHORT);
    let result = runner.run_incrementally("{ item { quick ... @defer { slow } } }", json!({})).await;
    let EngineExecutionResult::Incremental(result) = result else { panic!("{result:?}") };
    assert_eq!(json!({"item": {"quick": 1}}), data(&result.initial_result));
    let updates: Vec<_> = tokio::time::timeout(Duration::from_secs(10), result.into_updates().collect()).await.unwrap();
    let [Err(failure)] = &updates[..] else { panic!("{updates:?}") };
    assert_eq!("RequestTimeoutException: The request took too long.", failure.to_string());
    assert_eq!(1, stopped.load(SeqCst));
}

#[tokio::test]
async fn a_subscription_that_does_not_start_is_stopped() {
    let (runner, stopped) = runner(SHORT);
    let result = runner.run("subscription { late }").await;
    assert_eq!(vec![TOO_LONG.to_owned()], errors(&result));
    assert_eq!(1, stopped.load(SeqCst));
}

/// An event that takes too long fails alone, the next one is delivered.
#[tokio::test]
async fn each_event_has_its_own_time() {
    let (runner, _) = runner(SHORT);
    let result = runner.run_incrementally("subscription { count }", json!({})).await;
    let EngineExecutionResult::Subscription(results) = result else { panic!("{result:?}") };
    let results: Vec<_> = tokio::time::timeout(Duration::from_secs(10), results.collect()).await.unwrap();
    let results: Vec<_> = results.into_iter().map(|it| it.map(|it| (data(&it), errors(&it))).unwrap()).collect();
    let event = |number: i32| (json!({ "count": number }), vec![]);
    assert_eq!(vec![event(1), (Value::Null, vec![TOO_LONG.to_owned()]), event(3)], results);
}
