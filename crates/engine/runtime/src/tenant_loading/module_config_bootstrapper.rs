//! Turns the registry configs of the modules into their resolvers.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::code_injector::{Class, CodeInjector};
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_shared_bootstrap::execution_registry::{ExecutionRegistryConfigFile, InjectionStrategy};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use super::message_exceptions;
use super::module_resolvers::ModuleResolvers;

message_exceptions! {
    ClassNotFoundException,
}

/// Creates the executor factory of a tenant API for one module.
pub type ExecutorFactoryConstructor = Arc<
    dyn Fn(Arc<dyn CodeInjector>, &Arc<ExecutionRegistryConfigFile>) -> Result<Arc<dyn ExecutorFactory>, Throwable>
        + Send
        + Sync,
>;

/// The code that registry configs refer to by name. Upstream loads it with `Class.forName`, which
/// Rust does not have, so the service has to register it.
///
/// Upstream also passes a package prefix for generated types to the executor factory. Here the
/// constructor can capture what it needs.
#[derive(Clone, Default)]
pub struct CodeRegistry {
    executor_factories: IndexMap<String, ExecutorFactoryConstructor>,
    bootstrap_classes: IndexMap<String, Class>,
}
impl CodeRegistry {
    pub fn with_executor_factory<F>(mut self, name: impl Into<String>, constructor: F) -> Self
    where
        F: Fn(Arc<dyn CodeInjector>, &Arc<ExecutionRegistryConfigFile>) -> Result<Arc<dyn ExecutorFactory>, Throwable>
            + Send
            + Sync
            + 'static,
    {
        self.executor_factories.insert(name.into(), Arc::new(constructor));
        self
    }
    pub fn with_bootstrap_class(mut self, name: impl Into<String>, class: Class) -> Self {
        self.bootstrap_classes.insert(name.into(), class);
        self
    }
}

fn find<'a, T>(registered: &'a IndexMap<String, T>, name: &str) -> Result<&'a T, Throwable> {
    registered.get(name).ok_or_else(|| ClassNotFoundException(name.to_owned()).into())
}

/// Gives the resolvers of each source. The sources must have different keys.
///
/// The injector factory is asked for one injector per tenant, one after the other, and then told
/// that this is complete. Only after that are the executor factories created. Modules that use
/// [`InjectionStrategy::NONE`] get the naive injector, and need no injector factory.
pub async fn bootstrap_modules(
    sources: &[ModuleConfigSource],
    injector_factory: Option<&dyn TenantModuleInjectorFactory>,
    code: &CodeRegistry,
) -> Result<Vec<ModuleResolvers>, Throwable> {
    ModuleConfigSource::require_unique_keys(sources)?;
    // A tenant has one injector, also if it has modules for several tenant APIs.
    let mut bootstrap_classes: IndexMap<&str, Vec<&Class>> = IndexMap::default();
    for source in sources {
        let class = source.config().bootstrap_class.as_deref();
        let class = class.map(|name| find(&code.bootstrap_classes, name)).transpose()?;
        if source.config().injection_strategy == InjectionStrategy::SE_DEFINED {
            let classes = bootstrap_classes.entry(source.tenant_name()).or_default();
            classes.extend(class.filter(|class| !classes.contains(class)));
        }
    }
    let mut injectors = IndexMap::default();
    for (tenant, classes) in bootstrap_classes {
        let injector_factory = injector_factory.ok_or_else(|| {
            IllegalArgumentException(format!(
                "Service-defined execution manifests for tenant '{tenant}' require a TenantModuleInjectorFactory"
            ))
        })?;
        if classes.len() > 1 {
            let names = classes.iter().map(|class| class.name()).collect::<Vec<_>>().join(", ");
            return Err(IllegalArgumentException(format!(
                "Tenant '{tenant}' declares conflicting bootstrap classes across its config sources: {names}"
            ))
            .into());
        }
        injectors.insert(tenant, injector_factory.bootstrap(tenant, classes.first().copied()).await?);
    }
    if let Some(injector_factory) = injector_factory {
        injector_factory.on_bootstrap_complete().await?;
    }
    let create = |source: &ModuleConfigSource| {
        let config = source.config();
        let injector = match config.injection_strategy {
            InjectionStrategy::NONE => <dyn CodeInjector>::naive(),
            InjectionStrategy::SE_DEFINED => injectors[source.tenant_name()].clone(),
        };
        let constructor = find(&code.executor_factories, &config.executor_factory)?;
        Ok(ModuleResolvers::new(config.clone(), constructor(injector, config)?))
    };
    sources.iter().map(create).collect()
}
