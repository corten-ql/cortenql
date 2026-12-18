use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

thread_local! {
    static CURRENT: RefCell<Option<Arc<ViaductTenantNameContext>>> = const { RefCell::new(None) };
}

/// The tenant whose code is running, available to synchronous and asynchronous code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViaductTenantNameContext {
    pub tenant_name: Option<String>,
}
impl ViaductTenantNameContext {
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

pub struct TenantScope<F> {
    context: Arc<ViaductTenantNameContext>,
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
struct Restore(Option<Arc<ViaductTenantNameContext>>);
impl Drop for Restore {
    fn drop(&mut self) {
        CURRENT.set(self.0.take());
    }
}
