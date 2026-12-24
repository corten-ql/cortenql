// Ported from StandardViaductCancellationTest.kt. Here a request is cancelled by dropping its future or its stream.
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;

use cortenql_engine::api::execution_result::{IncrementalExecutionResult, PendingEntry};
use cortenql_engine::api::result_path::ResultPath;
use futures_util::future::pending;
use futures_util::stream::{self, StreamExt};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use super::*;
use crate::api::execution_result::ExecutionResult;

/// Counts how many of them were dropped.
struct Guard(Arc<AtomicUsize>);
impl Drop for Guard {
    fn drop(&mut self) {
        self.0.fetch_add(1, SeqCst);
    }
}
/// Starts waiting for something that does not come yet.
async fn starts<T>(future: &mut (impl Future<Output = T> + Unpin)) {
    assert!(timeout(Duration::from_millis(20), future).await.is_err(), "it is already done");
}

#[tokio::test]
async fn dropping_a_request_cancels_only_its_execution() {
    for is_incremental in [false, true] {
        let (entered, cancelled) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let release = Arc::new(Semaphore::new(0));
        let (enter, cancel, wait) = (entered.clone(), cancelled.clone(), release.clone());
        let cortenql = cortenql_over(move |_, incremental| {
            assert_eq!(is_incremental, incremental);
            enter.fetch_add(1, SeqCst);
            let (guard, wait) = (Guard(cancel.clone()), wait.clone());
            async move {
                let permit = wait.acquire().await.unwrap();
                permit.forget();
                std::mem::forget(guard);
                Ok(complete(json!({"test": "value"})))
            }
        });
        let request = || async {
            let input = ExecutionInput::new("{ test }");
            if !is_incremental {
                return cortenql.execute(input, &SchemaId::Base).await.unwrap().to_specification();
            }
            let mut results = cortenql.reactive_execute(input, &SchemaId::Base);
            results.next().await.unwrap().unwrap().to_specification()
        };
        let (mut first, mut second) = (Box::pin(request()), Box::pin(request()));
        starts(&mut first).await;
        starts(&mut second).await;
        assert_eq!((2, 0), (entered.load(SeqCst), cancelled.load(SeqCst)));
        drop(first);
        assert_eq!(1, cancelled.load(SeqCst));
        release.add_permits(1);
        assert_eq!(data(json!({"test": "value"})), JsonValue::from(second.await));
        assert_eq!(1, cancelled.load(SeqCst));
    }
}

#[tokio::test]
async fn dropping_the_stream_cancels_the_deferred_part() {
    let cancelled = Arc::new(AtomicUsize::new(0));
    let cancel = cancelled.clone();
    let cortenql = cortenql_over(move |_, _| {
        let guard = Guard(cancel.clone());
        let updates = stream::once(async move {
            let _guard = guard;
            pending().await
        });
        let initial = EngineResult::new(Some(map(json!({"__typename": "Query"}))), vec![]);
        let entries = vec![PendingEntry { id: "0".into(), path: ResultPath::root(), label: None }];
        let result = IncrementalExecutionResult::new(initial, entries, true, updates.boxed());
        async move { Ok(EngineExecutionResult::Incremental(result)) }
    });
    let mut results = cortenql.reactive_execute(ExecutionInput::new("{ test }"), &SchemaId::Base);
    // The results do not need it anymore, like the body of a response after its handler has returned.
    drop(cortenql);
    assert!(matches!(results.next().await, Some(Ok(ExecutionResult::Initial(_)))));
    starts(&mut results.next()).await;
    assert_eq!(0, cancelled.load(SeqCst));
    drop(results);
    assert_eq!(1, cancelled.load(SeqCst));
}
