//! Keeps the name of the tenant whose resolver is running, for as long as the future of the resolver
//! is polled. The engine wraps resolver calls in it.
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

thread_local! {
    /// The context of the code that this thread is running right now.
    static CURRENT: RefCell<Option<Arc<CortenQLTenantNameContext>>> = const { RefCell::new(None) };
}

/// The tenant whose code is running, available to synchronous and asynchronous code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CortenQLTenantNameContext {
    /// The name of the tenant. `None` if the tenant of the field is unknown.
    pub tenant_name: Option<String>,
}
impl CortenQLTenantNameContext {
    /// A context for this tenant. Use [`scope`](Self::scope) to make it current.
    pub fn new(tenant_name: Option<String>) -> Arc<Self> {
        Arc::new(Self { tenant_name })
    }
    /// `None` outside of [`scope`](Self::scope).
    #[cfg(test)]
    pub(crate) fn get_current() -> Option<Arc<Self>> {
        CURRENT.with_borrow(Clone::clone)
    }
    /// Keeps this context active while `future` runs, on whichever thread polls it.
    pub fn scope<F: Future>(self: Arc<Self>, future: F) -> TenantScope<F> {
        TenantScope { context: self, future: Box::pin(future) }
    }
}

/// A future that runs inside a [`CortenQLTenantNameContext`]. The context is current during every poll,
/// and the one before is restored after it.
pub struct TenantScope<F> {
    context: Arc<CortenQLTenantNameContext>,
    future: Pin<Box<F>>,
}
impl<F: Future> Future for TenantScope<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let _restore = Restore(CURRENT.replace(Some(self.context.clone())));
        self.future.as_mut().poll(cx)
    }
}

/// Restores the previous context, also when a poll panics.
struct Restore(Option<Arc<CortenQLTenantNameContext>>);
impl Drop for Restore {
    fn drop(&mut self) {
        CURRENT.set(self.0.take());
    }
}
