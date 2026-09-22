//! Builds the dispatcher registry from the modules of the tenants, and validates it.
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use log::warn;
use vd_engine_api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, NoOpCheckerExecutorFactory};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::TenantModuleException;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::proxy_resolver_factory::{NoOpProxyResolverFactory, ProxyResolverFactory};
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_service_api::tenant_module_injector_factory::{SharedTenantModuleInjectorFactory, TenantModuleInjectorFactory};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use super::executor_validator::{ExecutorValidator, ExecutorValidatorContext};
use super::missing_resolver_validator::MissingResolverValidationCtx;
use super::module_config_bootstrapper::{bootstrap_modules, CodeRegistry};
use super::module_resolvers::ModuleResolvers;
use super::validator::{Unvalidated, Validator};
use crate::dispatcher::{CheckerDispatcher, CheckerDispatcherImpl, DispatcherRegistry};
use crate::instrumented_dispatchers::{InstrumentedCheckerDispatcher, InstrumentedNodeResolverDispatcher};
use crate::loaders::{FieldResolverDispatcherImpl, NodeResolverDispatcherImpl};

type FieldCheckers = IndexMap<Coordinate, Arc<dyn CheckerExecutor>>;
type TypeCheckers = IndexMap<String, Arc<dyn CheckerExecutor>>;
type FieldResolvers = IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>;
type NodeResolvers = IndexMap<String, Arc<dyn NodeResolverExecutor>>;

pub struct DispatcherRegistryFactory {
    pub validator: Arc<dyn Validator<ExecutorValidatorContext>>,
    pub missing_resolver_validator: Arc<dyn Validator<MissingResolverValidationCtx>>,
    pub checker_executor_factory: Arc<dyn CheckerExecutorFactory>,
    pub resolver_instrumentation: Arc<dyn ViaductResolverInstrumentation>,
    pub proxy_resolver_factory: Arc<dyn ProxyResolverFactory>,
}
impl DispatcherRegistryFactory {
    /// With all validations, except that resolvers may be missing. Checks no access.
    pub fn new(schema: &EngineSchema, resolver_instrumentation: Arc<dyn ViaductResolverInstrumentation>) -> Self {
        Self {
            validator: Arc::new(ExecutorValidator::new(schema)),
            missing_resolver_validator: Arc::new(Unvalidated),
            checker_executor_factory: Arc::new(NoOpCheckerExecutorFactory),
            resolver_instrumentation,
            proxy_resolver_factory: Arc::new(NoOpProxyResolverFactory),
        }
    }

    /// Loads the modules from their configs. The built-in ones do not use the injector of the service.
    pub async fn create_from_configs(
        &self,
        schema: &EngineSchema,
        sources: &[ModuleConfigSource],
        builtin_sources: &[ModuleConfigSource],
        injector_factory: Option<&dyn TenantModuleInjectorFactory>,
        code: &CodeRegistry,
    ) -> Result<Arc<DispatcherRegistry>, Throwable> {
        let modules = bootstrap_modules(sources, injector_factory, code).await?;
        let naive = SharedTenantModuleInjectorFactory::naive();
        let builtin_modules = bootstrap_modules(builtin_sources, Some(&naive), code).await?;
        self.create(schema, &modules, &builtin_modules)
    }

    /// Skips modules that fail with a [`TenantModuleException`]. Two resolvers for the same field or
    /// node are an error.
    pub fn create(
        &self,
        schema: &EngineSchema,
        modules: &[ModuleResolvers],
        builtin_modules: &[ModuleResolvers],
    ) -> Result<Arc<DispatcherRegistry>, Throwable> {
        let mut resolvers = CollectedResolvers::default();
        let modules = modules.iter().map(|module| (module, false));
        for (module, is_builtin) in modules.chain(builtin_modules.iter().map(|module| (module, true))) {
            self.add_module(&mut resolvers, module, is_builtin, schema)?;
        }
        let (field_checkers, type_checkers) = self.checkers(schema)?;
        let CollectedResolvers { fields, nodes, .. } = resolvers;

        let mut registry = DispatcherRegistry::default();
        for (coordinate, executor) in &fields {
            let dispatcher = Arc::new(FieldResolverDispatcherImpl::new(executor.clone())?);
            registry.field_resolvers.insert(coordinate.clone(), dispatcher);
        }
        for (type_name, executor) in &nodes {
            let dispatcher = InstrumentedNodeResolverDispatcher {
                dispatcher: Arc::new(NodeResolverDispatcherImpl::new(executor.clone())),
                instrumentation: self.resolver_instrumentation.clone(),
            };
            registry.node_resolvers.insert(type_name.clone(), Arc::new(dispatcher));
        }
        let checker = |executor: &Arc<dyn CheckerExecutor>| -> Arc<dyn CheckerDispatcher> {
            Arc::new(InstrumentedCheckerDispatcher {
                dispatcher: Arc::new(CheckerDispatcherImpl::new(executor.clone())),
                instrumentation: self.resolver_instrumentation.clone(),
            })
        };
        for (coordinate, executor) in &field_checkers {
            registry.field_checkers.insert(coordinate.clone(), checker(executor));
        }
        for (type_name, executor) in &type_checkers {
            registry.type_checkers.insert(type_name.clone(), checker(executor));
        }

        let registry = Arc::new(registry);
        self.validator.validate(&ExecutorValidatorContext {
            field_resolver_executors: fields,
            node_resolver_executors: nodes,
            field_checker_executors: field_checkers,
            type_checker_executors: type_checkers,
            required_selection_set_registry: registry.clone(),
        })?;
        self.missing_resolver_validator
            .validate(&MissingResolverValidationCtx { dispatcher_registry: registry.clone() })?;
        Ok(registry)
    }

    fn add_module(
        &self,
        resolvers: &mut CollectedResolvers,
        module: &ModuleResolvers,
        is_builtin: bool,
        schema: &EngineSchema,
    ) -> Result<(), Throwable> {
        let fields = module.field_resolver_executors(schema);
        let executors = fields.and_then(|fields| Ok((fields, module.node_resolver_executors(schema)?)));
        let (fields, nodes) = match executors {
            Err(error) if error.is::<TenantModuleException>() => {
                warn!("Could not bootstrap {module}: {error:?}");
                return Ok(());
            }
            executors => executors?,
        };
        if fields.is_empty() && nodes.is_empty() {
            warn!("Bootstrapping {module} did not contribute any executors");
        }
        // The replacements of the proxy factory are validated, because they are what will run.
        for (coordinate, executor) in fields {
            let description = format!("field resolver for {}.{}", coordinate.0, coordinate.1);
            let origin = format!("{module} [{}]", executor.metadata().name);
            record_origin(&mut resolvers.field_origins, &coordinate, &description, origin, is_builtin)?;
            let proxy = self.proxy_resolver_factory.proxy_field(&executor);
            resolvers.fields.insert(coordinate, proxy.unwrap_or(executor));
        }
        for (type_name, executor) in nodes {
            let description = format!("node resolver for {type_name}");
            let origin = format!("{module} [{}]", executor.metadata().name);
            record_origin(&mut resolvers.node_origins, &type_name, &description, origin, is_builtin)?;
            let proxy = self.proxy_resolver_factory.proxy_node(&executor);
            resolvers.nodes.insert(type_name, proxy.unwrap_or(executor));
        }
        Ok(())
    }

    fn checkers(&self, schema: &EngineSchema) -> Result<(FieldCheckers, TypeCheckers), Throwable> {
        let factory = &self.checker_executor_factory;
        let (mut fields, mut types) = (IndexMap::default(), IndexMap::default());
        let objects = schema.schema().types.values().filter_map(|ty| ty.as_object());
        // Names that start with `__` are reserved for introspection.
        for object in objects.filter(|object| !object.name.starts_with("__")) {
            for field in object.fields.keys().filter(|field| !field.starts_with("__")) {
                if let Some(checker) = factory.checker_executor_for_field(schema, &object.name, field)? {
                    fields.insert((object.name.to_string(), field.to_string()), checker);
                }
            }
            if let Some(checker) = factory.checker_executor_for_type(schema, &object.name)? {
                types.insert(object.name.to_string(), checker);
            }
        }
        Ok((fields, types))
    }
}

#[derive(Default)]
struct CollectedResolvers {
    fields: FieldResolvers,
    nodes: NodeResolvers,
    /// Where the resolvers come from, for error messages.
    field_origins: IndexMap<Coordinate, String>,
    node_origins: IndexMap<String, String>,
}

fn record_origin<K: Hash + Eq + Clone>(
    origins: &mut IndexMap<K, String>,
    key: &K,
    description: &str,
    origin: String,
    is_builtin: bool,
) -> Result<(), Throwable> {
    let message = match origins.get(key) {
        None => {
            origins.insert(key.clone(), origin);
            return Ok(());
        }
        Some(previous) if is_builtin => format!(
            "Cannot replace built-in {description}: registration from {previous} conflicts with built-in \
             registration from {origin}."
        ),
        Some(previous) => format!("Duplicate {description}: registrations from {previous} and {origin}."),
    };
    Err(IllegalArgumentException(message).into())
}
