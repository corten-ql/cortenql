// Ported from core/shared/deferred/src/test/kotlin/viaduct/deferred/ThreadLocalCoroutineContextManagerTest.kt
use crate::deferred::job::{cancellation, Job};
use crate::deferred::thread_local_coroutine_context_manager::*;

fn is_current(job: &Job) -> bool {
    current_request_parent_job_or_null().is_some_and(|j| j.same(job))
}

#[tokio::test]
async fn request_contexts_nest_and_restore() {
    assert!(current_request_parent_job_or_null().is_none());
    let (outer, inner) = (Job::supervisor(None), Job::supervisor(None));
    with_request_parent_job(outer.clone(), async {
        assert!(is_current(&outer));
        with_request_parent_job(inner.clone(), async { assert!(is_current(&inner)) }).await;
        assert!(is_current(&outer));
    })
    .await;
    assert!(current_request_parent_job_or_null().is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn thread_local_is_consistent_across_suspension_points() {
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let job = Job::supervisor(None);
            tokio::spawn(with_request_parent_job(job.clone(), async move {
                for _ in 0..50 {
                    assert!(is_current(&job));
                    tokio::task::yield_now().await;
                }
            }))
        })
        .collect();
    for task in tasks {
        task.await.unwrap();
    }
}

#[test]
fn a_panicking_poll_restores_the_previous_context() {
    let context = CoroutineContext { job: Some(Job::supervisor(None)), ..Default::default() };
    let run = || context.run(|| panic!("boom"));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err());
    assert!(CoroutineContext::current().is_none());
}

#[test]
fn new_work_belongs_to_the_default_job_once_the_coroutine_has_finished() {
    let (job, default_job) = (Job::supervisor(None), Job::supervisor(None));
    let context = CoroutineContext {
        job: Some(job.clone()),
        default_job: Some(default_job.clone()),
        request_parent_job: None,
    };
    context.run(|| {
        let owner = || thread_local_owning_job_or_null().unwrap();
        let parent = || thread_local_coroutine_context().unwrap().job.unwrap();
        assert!(owner().same(&job) && parent().same(&job));
        job.complete();
        assert!(owner().same(&default_job) && parent().same(&default_job));
    });
    // A cancelled coroutine still owns its failures, but cannot parent new work.
    let cancelled = Job::supervisor(None);
    cancelled.cancel(cancellation("stop"));
    CoroutineContext { job: Some(cancelled.clone()), ..context }.run(|| {
        assert!(thread_local_owning_job_or_null().unwrap().same(&cancelled));
        assert!(thread_local_coroutine_context().unwrap().job.unwrap().same(&default_job));
    });
}
