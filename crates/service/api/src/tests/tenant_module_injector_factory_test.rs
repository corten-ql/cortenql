use std::sync::Arc;

use futures_util::future::{ready, BoxFuture, FutureExt};
use vd_shared_errors::throwable::Throwable;

use crate::code_injector::{Class, CodeInjector, NaiveCodeInjector};
use crate::tenant_module_injector_factory::{SharedTenantModuleInjectorFactory, TenantModuleInjectorFactory};

#[tokio::test]
async fn default_on_bootstrap_complete_does_nothing() {
    struct Factory;
    impl TenantModuleInjectorFactory for Factory {
        fn bootstrap<'a>(
            &'a self,
            _: &'a str,
            _: Option<&'a Class>,
        ) -> BoxFuture<'a, Result<Arc<dyn CodeInjector>, Throwable>> {
            ready(Ok(<dyn CodeInjector>::naive())).boxed()
        }
    }
    let injector = Factory.bootstrap("tenant", None).await.unwrap();
    assert!(Arc::ptr_eq(&<dyn CodeInjector>::naive(), &injector));
    Factory.on_bootstrap_complete().await.unwrap();
}

#[tokio::test]
async fn shared_factory_returns_the_same_injector_for_every_tenant() {
    // Not a zero-sized type, so that it has an address of its own.
    struct Injector(#[allow(dead_code)] u8);
    impl CodeInjector for Injector {
        fn get_provider(&self, class: &Class) -> Result<crate::code_injector::Provider, Throwable> {
            NaiveCodeInjector.get_provider(class)
        }
    }
    let shared: Arc<dyn CodeInjector> = Arc::new(Injector(0));
    let factory = SharedTenantModuleInjectorFactory::new(shared.clone());
    let class = Class::of::<String>();
    assert!(Arc::ptr_eq(&shared, &factory.bootstrap("tenant-a", None).await.unwrap()));
    assert!(Arc::ptr_eq(&shared, &factory.bootstrap("tenant-b", Some(&class)).await.unwrap()));
    factory.on_bootstrap_complete().await.unwrap();
}

#[tokio::test]
async fn naive_factory_always_returns_the_naive_injector() {
    let factory = SharedTenantModuleInjectorFactory::naive();
    let injector = factory.bootstrap("tenant-a", None).await.unwrap();
    assert!(Arc::ptr_eq(&<dyn CodeInjector>::naive(), &injector));
}
