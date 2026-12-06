use std::sync::Arc;

use futures_util::future::{ready, BoxFuture, FutureExt};
use vd_shared_errors::throwable::Throwable;

use crate::code_injector::{Class, CodeInjector};

/// Lets a service supply a separate [`CodeInjector`] for each tenant.
pub trait TenantModuleInjectorFactory: Send + Sync {
    /// Called once for each tenant with a service-defined manifest, one after the other.
    ///
    /// `tenant_name` is the slash-separated module name. `tenant_bootstrap_class` is the
    /// bootstrapper that the tenant declares in its configuration, if any. The injector is not
    /// used before [`on_bootstrap_complete`](Self::on_bootstrap_complete) has succeeded.
    fn bootstrap<'a>(
        &'a self,
        tenant_name: &'a str,
        tenant_bootstrap_class: Option<&'a Class>,
    ) -> BoxFuture<'a, Result<Arc<dyn CodeInjector>, Throwable>>;

    /// Called exactly once after all tenants are bootstrapped, even if there are none. Does
    /// nothing by default.
    fn on_bootstrap_complete(&self) -> BoxFuture<'_, Result<(), Throwable>> {
        ready(Ok(())).boxed()
    }
}

/// Uses the same injector for every tenant.
#[derive(Clone)]
pub struct SharedTenantModuleInjectorFactory {
    code_injector: Arc<dyn CodeInjector>,
}
impl SharedTenantModuleInjectorFactory {
    pub fn new(code_injector: Arc<dyn CodeInjector>) -> Self {
        Self { code_injector }
    }
    /// Kotlin: `NaiveTenantModuleInjectorFactory`.
    pub fn naive() -> Self {
        Self::new(<dyn CodeInjector>::naive())
    }
}
impl TenantModuleInjectorFactory for SharedTenantModuleInjectorFactory {
    fn bootstrap<'a>(
        &'a self,
        _tenant_name: &'a str,
        _tenant_bootstrap_class: Option<&'a Class>,
    ) -> BoxFuture<'a, Result<Arc<dyn CodeInjector>, Throwable>> {
        ready(Ok(self.code_injector.clone())).boxed()
    }
}
