// Ported from ModuleConfigBootstrapperTest.kt. That sources are read only once is tested with `ModuleConfigSource`.
use std::any::type_name;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::json;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::{Class, CodeInjector, NaiveCodeInjector};
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_shared_bootstrap::execution_registry::{FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use super::assert_contains;
use crate::tenant_loading::module_config_bootstrapper::{bootstrap_modules, ClassNotFoundException, CodeRegistry};
use crate::tests::failure;

struct NoExecutors;
impl ExecutorFactory for NoExecutors {
    fn create_field_resolver_executor(
        &self,
        _: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        unreachable!("not needed for bootstrapper tests")
    }
    fn create_node_resolver_executor(
        &self,
        _: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        unreachable!("not needed for bootstrapper tests")
    }
}

struct TestBootstrapClass;
struct OtherBootstrapClass;

/// Records the injector that the executor factory of each module gets, and whether the bootstrap was
/// complete by then.
#[derive(Default)]
struct Recording {
    tenants: Mutex<Vec<(String, Option<&'static str>)>>,
    injector: Option<Arc<dyn CodeInjector>>,
    is_complete: AtomicBool,
    completions: AtomicUsize,
    factories: Mutex<Vec<(Arc<dyn CodeInjector>, bool)>>,
}
impl TenantModuleInjectorFactory for Recording {
    fn bootstrap<'a>(
        &'a self,
        tenant_name: &'a str,
        class: Option<&'a Class>,
    ) -> BoxFuture<'a, Result<Arc<dyn CodeInjector>, Throwable>> {
        self.tenants.lock().unwrap().push((tenant_name.into(), class.map(Class::name)));
        ready(Ok(self.injector.clone().unwrap_or_else(<dyn CodeInjector>::naive))).boxed()
    }
    fn on_bootstrap_complete(&self) -> BoxFuture<'_, Result<(), Throwable>> {
        self.is_complete.store(true, Ordering::SeqCst);
        self.completions.fetch_add(1, Ordering::SeqCst);
        ready(Ok(())).boxed()
    }
}

fn code(recording: &Arc<Recording>) -> CodeRegistry {
    let recording = recording.clone();
    CodeRegistry::default()
        .with_bootstrap_class("test.Bootstrap", Class::of::<TestBootstrapClass>())
        .with_bootstrap_class("test.Other", Class::of::<OtherBootstrapClass>())
        .with_executor_factory("test.Factory", move |injector, _| {
            let is_complete = recording.is_complete.load(Ordering::SeqCst);
            recording.factories.lock().unwrap().push((injector, is_complete));
            Ok(Arc::new(NoExecutors))
        })
}

fn source(tenant: &str, api: &str, bootstrap_class: Option<&str>) -> ModuleConfigSource {
    let config = json!({
        "version": "2", "tenantName": tenant, "apiName": api, "executorFactory": "test.Factory",
        "injectionStrategy": "SE_DEFINED", "bootstrapClass": bootstrap_class,
    });
    ModuleConfigSource::from(InputStreamSource::from_string(config.to_string(), &format!("{tenant} {api}"))).unwrap()
}
/// Needs no injector of the service.
fn default_injected(tenant: &str) -> ModuleConfigSource {
    let config = json!({
        "version": "2", "tenantName": tenant, "apiName": "supplemental", "executorFactory": "test.Factory",
        "injectionStrategy": "NONE",
    });
    ModuleConfigSource::from(InputStreamSource::from_string(config.to_string(), "supplemental")).unwrap()
}

#[tokio::test]
async fn tenants_are_bootstrapped_once() {
    let recording = Arc::new(Recording::default());
    let sources = [
        source("alpha", "kotlin", None),
        source("beta", "kotlin", None),
        // The class comes from the source that has one.
        source("alpha", "other", Some("test.Bootstrap")),
    ];
    let modules = bootstrap_modules(&sources, Some(&*recording), &code(&recording)).await.unwrap();
    let alpha = ("alpha".to_owned(), Some(type_name::<TestBootstrapClass>()));
    assert_eq!(vec![alpha, ("beta".to_owned(), None)], *recording.tenants.lock().unwrap());
    let names: Vec<_> = modules.iter().map(ToString::to_string).collect();
    let name = |tenant, api| format!("ModuleResolvers(tenant={tenant}, api={api}, executorFactory=test.Factory)");
    assert_eq!(vec![name("alpha", "kotlin"), name("beta", "kotlin"), name("alpha", "other")], names);
}

#[tokio::test]
async fn invalid_sources() {
    let recording = Arc::new(Recording::default());
    let bootstrap = |sources: Vec<ModuleConfigSource>| {
        let recording = recording.clone();
        async move { bootstrap_modules(&sources, Some(&*recording), &code(&recording)).await }
    };
    let same_key = bootstrap(vec![source("alpha", "kotlin", None), source("alpha", "kotlin", None)]).await;
    assert_contains(&failure::<IllegalArgumentException>(same_key), &["<alpha, kotlin>"]);
    let classes = vec![source("alpha", "kotlin", Some("test.Bootstrap")), source("alpha", "b", Some("test.Other"))];
    let error = failure::<IllegalArgumentException>(bootstrap(classes).await);
    assert_contains(&error, &["'alpha' declares conflicting bootstrap classes", "TestBootstrapClass", "OtherBoot"]);
    let unknown = bootstrap(vec![source("alpha", "kotlin", Some("test.Unknown"))]).await;
    assert_contains(&failure::<ClassNotFoundException>(unknown), &["test.Unknown"]);
    let no_factory = bootstrap_modules(&[source("alpha", "kotlin", None)], None, &code(&recording)).await;
    assert_contains(&failure::<IllegalArgumentException>(no_factory), &["require a TenantModuleInjectorFactory"]);
    let no_code = bootstrap_modules(&[default_injected("alpha")], None, &CodeRegistry::default()).await;
    assert_contains(&failure::<ClassNotFoundException>(no_code), &["test.Factory"]);
}

#[tokio::test]
async fn executor_factories_get_their_injector_after_the_bootstrap() {
    let injector: Arc<dyn CodeInjector> = Arc::new(NaiveCodeInjector);
    let recording = Arc::new(Recording { injector: Some(injector.clone()), ..Default::default() });
    let sources = [source("alpha", "kotlin", Some("test.Bootstrap")), default_injected("alpha")];
    bootstrap_modules(&sources, Some(&*recording), &code(&recording)).await.unwrap();
    assert_eq!(1, recording.tenants.lock().unwrap().len());
    let factories = recording.factories.lock().unwrap();
    assert_eq!(vec![true, true], factories.iter().map(|(_, is_complete)| *is_complete).collect::<Vec<_>>());
    assert!(Arc::ptr_eq(&injector, &factories[0].0));
    assert!(Arc::ptr_eq(&<dyn CodeInjector>::naive(), &factories[1].0));
}

#[tokio::test]
async fn default_injected_modules_need_no_bootstrap() {
    let recording = Arc::new(Recording::default());
    assert_eq!(1, bootstrap_modules(&[default_injected("alpha")], None, &code(&recording)).await.unwrap().len());
    bootstrap_modules(&[default_injected("alpha")], Some(&*recording), &code(&recording)).await.unwrap();
    assert!(recording.tenants.lock().unwrap().is_empty());
    assert_eq!(1, recording.completions.load(Ordering::SeqCst));
    // Completes even without any modules.
    bootstrap_modules(&[], Some(&*recording), &code(&recording)).await.unwrap();
    assert_eq!(2, recording.completions.load(Ordering::SeqCst));
}
