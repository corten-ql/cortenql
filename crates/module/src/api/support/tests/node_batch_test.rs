// Ported from NodeBatchExecutionTest.kt and UniqueKeyPartitionTest.kt
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::exceptions::{TenantResolverException, TenantUsageException};
use cortenql_errors::throwable::{CancellationException, IllegalStateException, Throwable};
use tokio::sync::Barrier;
use tokio::time::timeout;

use crate::api::support::node_batch::{execute_node_batch, NodeBatchContext};
use crate::api::support::unique_key_partition::partition_by_unique_key;

type Values = Result<IndexMap<&'static str, String>, Throwable>;

/// The ID is the first letter of the context.
fn inputs(contexts: &[&'static str]) -> Vec<NodeBatchContext<&'static str>> {
    contexts.iter().map(|context| NodeBatchContext { context: *context, internal_id: context[..1].into() }).collect()
}
fn lowercase(contexts: Vec<&'static str>) -> Values {
    Ok(contexts.into_iter().map(|context| (context, context.to_lowercase())).collect())
}

#[tokio::test]
async fn batches_with_the_same_ids_run_concurrently() {
    let (batches, barrier) = (Mutex::new(vec![]), Barrier::new(2));
    let invoke = |mut contexts: Vec<_>| {
        batches.lock().unwrap().push(contexts.clone());
        contexts.reverse();
        async {
            barrier.wait().await;
            lowercase(contexts)
        }
    };
    let unwrap = |value| if value == "b1" { Err(Throwable::message("item failed")) } else { Ok(value) };
    let results = execute_node_batch(inputs(&["A1", "B1", "A2"]), "Node", invoke, unwrap);
    let results = timeout(Duration::from_secs(5), results).await.unwrap();
    assert_eq!([vec!["A1", "B1"], vec!["A2"]], batches.lock().unwrap()[..]);
    assert_eq!(("a1", "a2"), (results[0].as_deref().unwrap(), results[2].as_deref().unwrap()));
    assert_eq!("item failed", (**results[1].as_ref().unwrap_err()).to_string());
}

#[tokio::test]
async fn every_context_needs_one_result() {
    for (returned, problem) in
        [(vec!["A"], "was given a batch of size 2 but returned 1 elements"), (vec!["A", "foreign"], "foreign")]
    {
        let invoke = |_| std::future::ready(lowercase(returned.clone()));
        for result in execute_node_batch(inputs(&["A", "B"]), "Node", invoke, Ok).await {
            let error = result.unwrap_err();
            let error = error.downcast_ref::<TenantResolverException>().unwrap();
            assert_eq!("Node", error.resolver);
            assert!(error.cause.is::<TenantUsageException>());
            assert!(error.cause.to_string().contains(problem), "{}", error.cause);
        }
    }
}

#[tokio::test]
async fn a_failing_batch_does_not_affect_others() {
    let failures = [IllegalStateException("failed".into()).into(), CancellationException::new("cancelled").into()];
    for failure in failures {
        let failure: Throwable = failure;
        let invoke = |contexts: Vec<_>| {
            std::future::ready(if contexts.contains(&"A2") { Err(failure.clone()) } else { lowercase(contexts) })
        };
        let results = execute_node_batch(inputs(&["A1", "B1", "A2", "B2"]), "Node", invoke, Ok).await;
        assert_eq!(("a1", "b1"), (results[0].as_deref().unwrap(), results[1].as_deref().unwrap()));
        for result in &results[2..] {
            let error = result.as_ref().unwrap_err().downcast_ref::<TenantResolverException>().unwrap();
            assert!(error.cause.same(&failure));
        }
    }
}

#[tokio::test]
async fn a_cancelled_request_stops_its_batches() {
    struct Guard<'a>(&'a AtomicBool);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            self.0.store(true, SeqCst);
        }
    }
    let stopped = AtomicBool::new(false);
    let invoke = |_: Vec<_>| async {
        let _guard = Guard(&stopped);
        std::future::pending::<Values>().await
    };
    let mut request = Box::pin(execute_node_batch(inputs(&["A"]), "Node", invoke, Ok));
    assert!(timeout(Duration::from_millis(10), &mut request).await.is_err());
    assert!(!stopped.load(SeqCst));
    drop(request);
    assert!(stopped.load(SeqCst));
}

#[tokio::test]
async fn without_input_there_are_no_batches() {
    let invoke = |_: Vec<_>| async { panic!("there is nothing to resolve") };
    assert!(execute_node_batch(inputs(&[]), "Node", invoke, |value: String| Ok(value)).await.is_empty());
}

#[test]
fn groups_have_unique_keys() {
    let groups = |values: &[&'static str]| partition_by_unique_key(values.to_vec(), |value| value.as_bytes()[0]);
    let expected = [vec!["a1", "b1", "c1"], vec!["a2", "b2"], vec!["a3"]];
    assert_eq!(expected, groups(&["a1", "a2", "b1", "a3", "b2", "c1"])[..]);
    assert!(groups(&[]).is_empty());
}
