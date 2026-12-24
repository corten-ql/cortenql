//! Builds the dispatcher registry from the modules of the tenants, and validates it.
//!
//! [`DispatcherRegistryFactory::create`] is the entry point of this group. The registry that it returns is what
//! execution uses to find resolvers and checkers, and what the planner uses to find required selections.
use std::hash::Hash;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::ExtendedType;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use log::warn;

use super::executor_validator::{ExecutorValidator, ExecutorValidatorContext};
use super::missing_resolver_validator::MissingResolverValidationCtx;
use super::module_resolvers::ModuleResolvers;
use super::validator::{Unvalidated, Validator};
use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, NoOpCheckerExecutorFactory};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::exceptions::TenantModuleException;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;
use crate::api::resolver_instrumentation::CortenQLResolverInstrumentation;
use crate::runtime::instrumentation::dispatchers::{InstrumentedCheckerDispatcher, InstrumentedNodeResolverDispatcher};
use crate::runtime::resolvers::dispatcher::{CheckerDispatcher, CheckerDispatcherImpl, DispatcherRegistry};
use crate::runtime::resolvers::loaders::{FieldResolverDispatcherImpl, NodeResolverDispatcherImpl};

/// Checker executors by the coordinate of their field.
type FieldCheckers = IndexMap<Coordinate, Arc<dyn CheckerExecutor>>;
/// Checker executors by the name of their type.
type TypeCheckers = IndexMap<String, Arc<dyn CheckerExecutor>>;
/// Field resolver executors by coordinate.
type FieldResolvers = IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>;
/// Node resolver executors by the name of their type.
type NodeResolvers = IndexMap<String, Arc<dyn NodeResolverExecutor>>;

/// Creates a `DispatcherRegistry`. The fields say how; `new` gives the defaults.
pub struct DispatcherRegistryFactory {
    /// Checks all executors and what they require, once the registry exists.
    pub validator: Arc<dyn Validator<ExecutorValidatorContext>>,
    /// Checks the complete registry. By default it accepts everything.
    pub missing_resolver_validator: Arc<dyn Validator<MissingResolverValidationCtx>>,
    /// Asked for the checker of every field and every object type of the schema.
    pub checker_executor_factory: Arc<dyn CheckerExecutorFactory>,
    /// Wrapped around the node resolvers and the checkers of the registry.
    pub resolver_instrumentation: Arc<dyn CortenQLResolverInstrumentation>,
}
impl DispatcherRegistryFactory {
    /// A factory with all validations, except that resolvers may be missing.
    ///
    /// It creates no checkers.
    pub fn new(schema: &EngineSchema, resolver_instrumentation: Arc<dyn CortenQLResolverInstrumentation>) -> Self {
        Self {
            validator: Arc::new(ExecutorValidator::new(schema)),
            missing_resolver_validator: Arc::new(Unvalidated),
            checker_executor_factory: Arc::new(NoOpCheckerExecutorFactory),
            resolver_instrumentation,
        }
    }

    /// Creates the executors of the modules and the checkers of the schema, and validates the result.
    ///
    /// `builtin_modules` come after `modules`. Modules that fail with a [`TenantModuleException`] are skipped with a
    /// warning. Two resolvers for the same field or node are an error, also across modules, and so is every failure
    /// of a validator. Field resolvers are registered without instrumentation, which is added for each request.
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

    /// Creates the executors of one module and adds them to `resolvers`.
    ///
    /// A module that fails with a `TenantModuleException` adds nothing. Fails if a field or node has a resolver
    /// already.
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
        for (coordinate, executor) in fields {
            let description = format!("field resolver for {}.{}", coordinate.0, coordinate.1);
            let origin = format!("{module} [{}]", executor.metadata().name);
            record_origin(&mut resolvers.field_origins, &coordinate, &description, origin, is_builtin)?;
            resolvers.fields.insert(coordinate, executor);
        }
        for (type_name, executor) in nodes {
            let description = format!("node resolver for {type_name}");
            let origin = format!("{module} [{}]", executor.metadata().name);
            record_origin(&mut resolvers.node_origins, &type_name, &description, origin, is_builtin)?;
            resolvers.nodes.insert(type_name, executor);
        }
        Ok(())
    }

    /// The checkers that the factory has for the fields and object types of the schema, without introspection.
    ///
    /// Fails if it has one that would never run, since whoever wrote it relies on it.
    fn checkers(&self, schema: &EngineSchema) -> Result<(FieldCheckers, TypeCheckers), Throwable> {
        let factory = &self.checker_executor_factory;
        let (mut fields, mut types) = (IndexMap::default(), IndexMap::default());
        self.check_that_checkers_run(schema)?;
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

    /// Fails if the factory has a checker for an interface, a field of one, a union or a root type.
    ///
    /// Values always have an object type, so the engine never looks for a checker of the others. The object of a root
    /// type is not the value of a field, and only those are checked.
    fn check_that_checkers_run(&self, schema: &EngineSchema) -> Result<(), Throwable> {
        let factory = &self.checker_executor_factory;
        let unused = |what: String, instead: &str| {
            Err(IllegalArgumentException(format!("The access check for {what} would never run. {instead}")).into())
        };
        let schema_definition = &schema.schema().schema_definition;
        let roots = [&schema_definition.query, &schema_definition.mutation, &schema_definition.subscription];
        for root in roots.into_iter().flatten() {
            if factory.checker_executor_for_type(schema, &root.name)?.is_some() {
                return unused(format!("the root type {}", root.name), "Check its fields instead.");
            }
        }
        for ty in schema.schema().types.values() {
            let (kind, interface) = match ty {
                ExtendedType::Interface(interface) => ("interface", Some(interface)),
                ExtendedType::Union(_) => ("union", None),
                _ => continue,
            };
            let name = ty.name();
            if factory.checker_executor_for_type(schema, name)?.is_some() {
                return unused(format!("the {kind} {name}"), "Check its object types instead.");
            }
            for field in interface.into_iter().flat_map(|interface| interface.fields.keys()) {
                if factory.checker_executor_for_field(schema, name, field)?.is_some() {
                    let instead = "Check the field of its object types instead.";
                    return unused(format!("the field {name}.{field} of an interface"), instead);
                }
            }
        }
        Ok(())
    }
}

/// The executors of all modules so far.
#[derive(Default)]
struct CollectedResolvers {
    /// The field resolvers of all modules.
    fields: FieldResolvers,
    /// The node resolvers of all modules.
    nodes: NodeResolvers,
    /// Where the resolvers come from, for error messages.
    field_origins: IndexMap<Coordinate, String>,
    /// Like `field_origins`, for node resolvers.
    node_origins: IndexMap<String, String>,
}

/// Remembers that `origin` registered a resolver for `key`.
///
/// Fails if another registration exists. The message names both, and says so if a built-in module is the second.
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
