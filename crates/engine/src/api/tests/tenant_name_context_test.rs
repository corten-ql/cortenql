use std::panic::{catch_unwind, AssertUnwindSafe};

use futures_util::future::{join, poll_immediate, FutureExt};

use crate::api::viaduct_tenant_name_context::ViaductTenantNameContext;

fn current() -> Option<String> {
    ViaductTenantNameContext::get_current().map(|context| context.tenant_name.clone().unwrap_or("none".into()))
}
fn tenant(name: Option<&str>) -> std::sync::Arc<ViaductTenantNameContext> {
    ViaductTenantNameContext::new(name.map(str::to_owned))
}

#[tokio::test]
async fn is_available_only_inside_the_scope() {
    assert_eq!(None, current());
    let inner = tenant(Some("outer")).scope(async {
        assert_eq!(Some("inner".into()), tenant(Some("inner")).scope(async { current() }).await);
        current()
    });
    assert_eq!(Some("outer".into()), inner.await);
    assert_eq!(Some("none".into()), tenant(None).scope(async { current() }).await);
    assert_eq!(None, current());
}
#[tokio::test]
async fn interleaved_tasks_keep_their_own_context() {
    let task = |name| {
        tenant(Some(name)).scope(async move {
            for _ in 0..3 {
                assert_eq!(Some(name.to_owned()), current());
                tokio::task::yield_now().await;
            }
        })
    };
    join(task("a"), task("b")).await;
    assert_eq!(None, current());
}
#[tokio::test]
async fn other_threads_do_not_see_it() {
    let seen = tenant(Some("a")).scope(async { std::thread::spawn(current).join().unwrap() }).await;
    assert_eq!(None, seen);
}
#[test]
fn is_restored_after_a_panic() {
    let scope = tenant(Some("a")).scope(async { panic!("expected by the test") });
    assert!(catch_unwind(AssertUnwindSafe(|| poll_immediate(scope).now_or_never())).is_err());
    assert_eq!(None, current());
}
