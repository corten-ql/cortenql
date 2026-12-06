// Ported from core/shared/deferred/src/test/kotlin/viaduct/deferred/DeferredExtensionsTest.kt
//
// Not ported: cases about CompletionException, ExecutionException and
// CompletionHandlerException, which have no Rust counterpart. The fatal-failure cases use a
// panic instead of a JVM Error.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;

use viaduct_errors::throwable::{MessageException, Throwable};

use crate::deferred::deferred::{AnyDeferred, CompletableDeferred, Deferred, Outcome};
use crate::deferred::deferred_extensions::*;
use crate::deferred::job::{cancellation, Job};
use crate::deferred::thread_local_coroutine_context_manager::CoroutineContext;

fn boom() -> Throwable {
    Throwable::message("boom")
}
fn in_request<R>(job: &Job, block: impl FnOnce() -> R) -> R {
    let request_parent_job = Some(job.clone());
    CoroutineContext { request_parent_job, ..Default::default() }.run(block)
}
fn pending<T: Value>() -> CompletableDeferred<T> {
    CompletableDeferred::new(None)
}
#[track_caller]
fn value<T: Value + std::fmt::Debug>(d: &Deferred<T>) -> T {
    d.get_completed().expect("completed").expect("success")
}
#[track_caller]
fn is_boom<T: Value>(d: &Deferred<T>) -> bool {
    d.failure().expect("failure").downcast_ref::<MessageException>().is_some_and(|e| e.0 == "boom")
}
/// Runs a check once on an already completed source and once on one that completes later.
fn fast_and_slow<R: Value>(
    outcome: Outcome<i32>,
    derive: impl Fn(&Deferred<i32>) -> Deferred<R>,
    check: impl Fn(Deferred<R>),
) {
    check(derive(&to_deferred(outcome.clone())));
    let source = pending();
    let derived = derive(&source);
    assert!(!derived.is_completed());
    source.complete_with(outcome);
    check(derived);
}

#[test]
fn a_deferred_is_a_direct_child_of_an_active_request_parent() {
    let job = Job::supervisor(None);
    let (a, b, c) = in_request(&job, || {
        (completable_deferred::<i32>(), completable_deferred::<i32>(), completable_deferred::<i32>())
    });
    assert_eq!(3, job.child_count());
    // Neither failure nor cancellation of a child reaches the parent or a sibling.
    a.complete_exceptionally(boom());
    b.cancel(cancellation("child"));
    assert!(job.is_active() && !c.is_completed());
    assert_eq!(1, job.child_count());
    job.cancel(cancellation("request"));
    assert!(c.is_cancelled());
    let late = in_request(&job, completable_deferred::<i32>);
    assert!(!late.is_completed(), "an inactive parent does not adopt new work");
    assert!(!completable_deferred::<i32>().is_completed());
}

#[test]
fn a_child_job_is_cancelled_with_its_parent_but_not_the_reverse() {
    let parent = Job::supervisor(None);
    let (a, b) = (Job::supervisor(Some(&parent)), Job::supervisor(Some(&parent)));
    a.cancel(cancellation("a"));
    assert!(parent.is_active() && b.is_active());
    parent.cancel(cancellation("parent"));
    assert!(b.is_cancelled());
    assert!(CompletableDeferred::<i32>::new(Some(&parent)).is_cancelled());
}

#[tokio::test]
async fn awaiting_returns_the_outcome_to_every_reader() {
    let d = pending::<i32>();
    let readers: Vec<_> = (0..3).map(|_| tokio::spawn(d.deferred().into_future())).collect();
    tokio::task::yield_now().await;
    assert!(d.complete(7));
    assert!(!d.complete(8) && !d.cancel(cancellation("late")));
    for reader in readers {
        assert_eq!(Ok(7), reader.await.unwrap());
    }
    assert_eq!(Ok(7), (&*d).await);
}
use std::future::IntoFuture;

#[test]
fn then_apply() {
    fast_and_slow(Ok(2), |d| d.then_apply(|v| Ok(v * 10)), |d| assert_eq!(20, value(&d)));
    fast_and_slow(Ok(2), |d| d.then_apply(|_| Err::<i32, _>(boom())), |d| assert!(is_boom(&d)));
    let uncalled = |d: &Deferred<i32>| d.then_apply(|_| -> Outcome<i32> { panic!("called") });
    fast_and_slow(Err(boom()), uncalled, |d| assert!(is_boom(&d)));
    fast_and_slow(Err(cancellation("x")), uncalled, |d| assert!(d.is_cancelled()));
}

#[test]
fn handle_observes_every_outcome() {
    let observe = |d: &Deferred<i32>| {
        d.handle(|o| Ok(o.map_or_else(|e| e.is_cancellation() as i32 - 2, |v| v)))
    };
    fast_and_slow(Ok(5), observe, |d| assert_eq!(5, value(&d)));
    fast_and_slow(Err(boom()), observe, |d| assert_eq!(-2, value(&d)));
    // Independent cancellation of the source is an outcome too.
    fast_and_slow(Err(cancellation("x")), observe, |d| assert_eq!(-1, value(&d)));
    fast_and_slow(Ok(1), |d| d.handle(|_| Err::<(), _>(boom())), |d| assert!(is_boom(&d)));
}

#[test]
fn handle_does_not_recover_the_cancellation_of_its_own_caller() {
    let source = pending::<i32>();
    let caller = Job::supervisor(None);
    let context = CoroutineContext { job: Some(caller.clone()), ..Default::default() };
    let slow = context.run(|| source.handle(|_| -> Outcome<i32> { panic!("called") }));
    caller.cancel(cancellation("caller"));
    source.cancel(cancellation("caller"));
    assert!(slow.is_cancelled());
    let fast = context.run(|| source.handle(|_| -> Outcome<i32> { panic!("called") }));
    assert!(fast.is_cancelled());
}

#[test]
fn handle_skips_its_handler_when_the_request_is_cancelled() {
    let job = Job::supervisor(None);
    let source = pending::<i32>();
    let d = in_request(&job, || source.handle(|_| -> Outcome<i32> { panic!("called") }));
    job.cancel(cancellation("request"));
    source.complete(1);
    assert!(d.is_cancelled());
}

#[test]
fn then_compose() {
    let inner = |v: i32| Ok(completed_deferred(v + 1));
    fast_and_slow(Ok(1), |d| d.then_compose(inner), |d| assert_eq!(2, value(&d)));
    fast_and_slow(Err(boom()), |d| d.then_compose(inner), |d| assert!(is_boom(&d)));
    fast_and_slow(
        Ok(1),
        |d| d.then_compose(|_| Ok(exceptional_deferred::<i32>(boom()))),
        |d| assert!(is_boom(&d)),
    );
    fast_and_slow(
        Ok(1),
        |d| d.then_compose(|_| Err::<Deferred<i32>, _>(boom())),
        |d| assert!(is_boom(&d)),
    );
    fast_and_slow(
        Ok(1),
        |d| d.then_compose(|_| Ok(cancelled_deferred::<i32>(cancellation("inner")))),
        |d| assert!(d.is_cancelled()),
    );
}

#[test]
fn cancelling_a_composed_result_cancels_the_inner_deferred() {
    for fails in [false, true] {
        let (outer, inner) = (pending::<i32>(), pending::<i32>());
        let i = inner.deferred();
        let d = if fails {
            outer.exceptionally_compose(move |_| Ok(i))
        } else {
            outer.then_compose(move |_| Ok(i))
        };
        outer.complete_with(if fails { Err(boom()) } else { Ok(1) });
        assert!(!inner.is_completed());
        d.cancel(cancellation("caller"));
        assert!(inner.is_cancelled());
    }
}

#[test]
fn exceptionally_recovers_failures_but_not_cancellation() {
    let plain = |d: &Deferred<i32>| d.exceptionally(|_| Ok(-1));
    let composed = |d: &Deferred<i32>| d.exceptionally_compose(|_| Ok(completed_deferred(-1)));
    for derive in [&plain as &dyn Fn(&Deferred<i32>) -> Deferred<i32>, &composed] {
        fast_and_slow(Ok(3), derive, |d| assert_eq!(3, value(&d)));
        fast_and_slow(Err(boom()), derive, |d| assert_eq!(-1, value(&d)));
        fast_and_slow(Err(cancellation("x")), derive, |d| assert!(d.is_cancelled()));
    }
    let other = || Err(Throwable::message("original"));
    fast_and_slow(other(), |d| d.exceptionally(|_| Err(boom())), |d| assert!(is_boom(&d)));
    fast_and_slow(
        other(),
        |d| d.exceptionally_compose(|_| Ok(exceptional_deferred(boom()))),
        |d| assert!(is_boom(&d)),
    );
}

#[test]
fn then_combine_waits_for_both_in_either_order() {
    for first in [0, 1] {
        let sources = [pending::<i32>(), pending::<i32>()];
        let d = sources[0].then_combine(&sources[1], |a, b| Ok(a * 10 + b));
        sources[first].complete(first as i32 + 1);
        assert!(!d.is_completed());
        sources[1 - first].complete(2 - first as i32);
        assert_eq!(12, value(&d));
    }
    let (ok, failed) = (completed_deferred(1), exceptional_deferred::<i32>(boom()));
    assert!(is_boom(&ok.then_combine(&failed, |a, b| Ok(a + b))));
    assert!(is_boom(&failed.then_combine(&ok, |a, b| Ok(a + b))));
    assert!(is_boom(&ok.then_combine(&ok, |_, _| Err::<(), _>(boom()))));
}

#[test]
fn concurrent_completion_settles_every_combination() {
    for _ in 0..500 {
        let (a, b) = (pending::<i32>(), pending::<i32>());
        let d = a.then_combine(&b, |x, y| Ok(x + y));
        std::thread::scope(|s| {
            s.spawn(|| a.complete(1));
            s.spawn(|| b.complete(2));
        });
        assert_eq!(3, value(&d));
    }
}

fn any(ds: &[&CompletableDeferred<i32>]) -> Vec<Arc<dyn AnyDeferred>> {
    ds.iter().map(|d| Arc::new(d.deferred()) as Arc<dyn AnyDeferred>).collect()
}

#[test]
fn wait_all_deferreds_waits_for_all_and_reports_the_first_failure() {
    assert_eq!((), value(&wait_all_deferreds(vec![])));
    let (a, b, c) = (pending(), pending(), pending());
    let all = wait_all_deferreds(any(&[&a, &b, &c]));
    b.complete_exceptionally(boom());
    assert!(!all.is_completed() && !a.is_completed() && !c.is_completed());
    c.complete_exceptionally(Throwable::message("second"));
    a.complete(1);
    assert!(is_boom(&all));
    assert!(is_boom(&wait_all_deferreds(any(&[&a, &b, &c]))));

    let (a, b) = (pending(), pending());
    let all = wait_all_deferreds(any(&[&a, &b]));
    a.complete(1);
    all.cancel(cancellation("caller"));
    assert!(b.is_cancelled());

    let many: Vec<_> = (0..10_000).map(|_| pending()).collect();
    let all = wait_all_deferreds(any(&many.iter().collect::<Vec<_>>()));
    many.iter().for_each(|d| assert!(d.complete(1)));
    assert_eq!((), value(&all));
}

#[test]
fn a_panicking_transformation_cancels_the_request_instead_of_hanging() {
    let job = Job::supervisor(None);
    let source = pending::<i32>();
    let (d, sibling) = in_request(&job, || {
        (source.then_apply(|_| -> Outcome<i32> { panic!("bug") }), completable_deferred::<i32>())
    });
    source.complete(1);
    let failure = d.failure().unwrap();
    assert!(failure.is::<FatalCompletionCancellationException>());
    assert_eq!("bug", failure.throwable_cause().unwrap().to_string().replace("MessageException: ", ""));
    assert!(job.is_cancelled() && sibling.is_cancelled());
}

#[test]
fn handle_accepts_immediate_and_deferred_values() {
    let run = |v| match handle(move || v, |o: Outcome<i32>| Ok(o.unwrap_or(-1))).unwrap() {
        MaybeDeferred::Value(v) => v,
        MaybeDeferred::Deferred(d) => value(&d),
    };
    assert_eq!(1, run(Ok(MaybeDeferred::Value(1))));
    assert_eq!(-1, run(Err(boom())));
    assert_eq!(2, run(Ok(MaybeDeferred::Deferred(completed_deferred(2)))));
}

#[tokio::test]
async fn as_deferred_adapts_ready_and_pending_futures() {
    assert_eq!(1, value(&as_deferred(async { Ok(1) })));
    assert!(is_boom(&as_deferred(async { Err::<i32, _>(boom()) })));
    let d = as_deferred(async {
        tokio::time::sleep(Duration::from_millis(1)).await;
        Ok(2)
    });
    assert!(!d.is_completed());
    assert_eq!(Ok(2), d.await);
}

#[tokio::test]
async fn cancelling_the_adapter_aborts_its_future() {
    struct OnDrop(Arc<AtomicUsize>);
    impl Drop for OnDrop {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }
    let dropped = Arc::new(AtomicUsize::new(0));
    let guard = OnDrop(dropped.clone());
    let d = as_deferred(async move {
        let _guard = guard;
        std::future::pending::<Outcome<i32>>().await
    });
    d.cancel(cancellation("caller"));
    tokio::time::timeout(Duration::from_secs(5), async {
        while dropped.load(SeqCst) == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_panicking_future_cancels_its_request() {
    let job = Job::supervisor(None);
    let (d, sibling) = in_request(&job, || {
        let d = as_deferred(async {
            tokio::task::yield_now().await;
            panic!("bug")
        });
        (d, completable_deferred::<i32>())
    });
    let outcome: Outcome<i32> = d.await;
    assert!(outcome.unwrap_err().is::<FatalCompletionCancellationException>());
    assert!(job.is_cancelled() && sibling.is_cancelled());

    let job = Job::supervisor(None);
    let ready = || in_request(&job, || as_deferred::<i32, _>(async { panic!("bug") }));
    assert!(catch_unwind(AssertUnwindSafe(ready)).is_err());
    assert!(job.is_cancelled());

    // An ordinary failure stays with its own deferred.
    let job = Job::supervisor(None);
    let d: Deferred<i32> = in_request(&job, || {
        as_deferred(async {
            tokio::task::yield_now().await;
            Err(boom())
        })
    });
    let _ = (&d).await;
    assert!(is_boom(&d) && job.is_active());
}
