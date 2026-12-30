//! Builds the dispatcher registry from the modules of the service, and validates it.
//!
//! [`DispatcherRegistryFactory::create`] is the entry point of this group. The registry that it returns is what
//! execution uses to find resolvers and checkers, and what the planner uses to find required selections.
use std::collections::HashMap;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::{ExtendedType, InterfaceType};
use cortenql_errors::error::{Error, InvalidArgumentError};
use log::warn;

use super::executor_validator::{validate_executors, LoadedExecutors};
use super::missing_resolver_validator::validate_no_missing_resolvers;
use super::module_resolvers::{ModuleResolvers, ResolverOfField, ResolverOfNode};
use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::errors::ModuleError;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;
use crate::runtime::module_loading::combined_checker::combine;
use crate::runtime::resolvers::dispatcher::{CheckerDispatcher, DispatcherRegistry};
use crate::runtime::resolvers::loaders::{FieldResolverDispatcher, NodeResolverDispatcher};

/// Checker executors by the coordinate of their field.
type FieldCheckers = IndexMap<Coordinate, Arc<dyn CheckerExecutor>>;
/// Checker executors by the name of their type.
type TypeCheckers = IndexMap<String, Arc<dyn CheckerExecutor>>;
/// Field resolver executors by coordinate.
type FieldResolvers = IndexMap<Coordinate, Arc<dyn FieldResolverExecutor>>;
/// Node resolver executors by the name of their type.
type NodeResolvers = IndexMap<String, Arc<dyn NodeResolverExecutor>>;

/// Creates a `DispatcherRegistry`. The fields say how. By default there are no checkers, and resolvers may be missing.
pub struct DispatcherRegistryFactory {
    /// Each is asked for a checker of every field and every object type of the schema. If several have one, all of them
    /// must allow access. Without any, nothing is checked.
    pub checker_factories: Vec<Arc<dyn CheckerExecutorFactory>>,
    /// Whether a field or a node type with `@resolver` may have no resolver.
    pub allows_missing_resolvers: bool,
}
impl Default for DispatcherRegistryFactory {
    fn default() -> Self {
        Self { checker_factories: Vec::new(), allows_missing_resolvers: true }
    }
}
impl DispatcherRegistryFactory {
    /// Creates the executors of the modules and the checkers of the schema, and validates the result.
    ///
    /// `builtin_modules` come after `modules`. Modules that fail with a [`ModuleError`] are skipped with a
    /// warning. Two resolvers for the same field or node are an error, also across modules, and so is
    /// everything that breaks a rule for resolvers and checkers.
    pub fn create(
        &self,
        schema: &EngineSchema,
        modules: &[ModuleResolvers],
        builtin_modules: &[ModuleResolvers],
    ) -> Result<Arc<DispatcherRegistry>, Error> {
        let mut loaded = load_modules(modules, false, schema)?;
        loaded.extend(load_modules(builtin_modules, true, schema)?);
        check_unique_resolvers(&loaded)?;
        self.check_that_checkers_run(schema)?;

        let resolvers = CollectedResolvers::of(loaded);
        let (field_checkers, type_checkers) = self.checkers(schema)?;
        let registry = Arc::new(new_registry(&resolvers, &field_checkers, &type_checkers)?);

        let executors = LoadedExecutors {
            field_resolvers: &resolvers.fields,
            field_checkers: &field_checkers,
            type_checkers: &type_checkers,
            registry: &*registry,
        };
        validate_executors(schema, &executors)?;
        if !self.allows_missing_resolvers {
            validate_no_missing_resolvers(schema, &registry)?;
        }
        // Last, because a mistake in a fragment that a resolver requires is reported with the name of the field.
        for module in modules {
            module.check_fragments(schema)?;
        }
        Ok(registry)
    }

    /// The checkers for the fields and object types of the schema, without introspection.
    fn checkers(&self, schema: &EngineSchema) -> Result<(FieldCheckers, TypeCheckers), Error> {
        let (mut fields, mut types) = (IndexMap::default(), IndexMap::default());
        let objects = schema.schema().types.values().filter_map(|ty| ty.as_object());
        // Names that start with `__` are reserved for introspection.
        for object in objects.filter(|object| !object.name.starts_with("__")) {
            for field in object.fields.keys().filter(|field| !field.starts_with("__")) {
                if let Some(checker) = self.field_checker(schema, &object.name, field)? {
                    fields.insert(Coordinate::new(object.name.as_str(), field.as_str()), checker);
                }
            }
            if let Some(checker) = self.type_checker(schema, &object.name)? {
                types.insert(object.name.to_string(), checker);
            }
        }
        Ok((fields, types))
    }

    /// Fails if there is a checker for an interface, a field of one, a union or a root type, or for a type that
    /// groups mutations. It would never run, or too late, but whoever wrote it relies on it.
    ///
    /// Values always have an object type, so the engine never looks for a checker of the others. The object of a root
    /// type is not the value of a field, and only those are checked.
    fn check_that_checkers_run(&self, schema: &EngineSchema) -> Result<(), Error> {
        let schema_definition = &schema.schema().schema_definition;
        let roots = [&schema_definition.query, &schema_definition.mutation, &schema_definition.subscription];
        for root in roots.into_iter().flatten() {
            if self.type_checker(schema, &root.name)?.is_some() {
                return Err(never_runs(&format!("the root type {}", root.name), "Check its fields instead."));
            }
        }
        for ty in schema.schema().types.values() {
            self.check_is_no_checked_namespace(schema, ty.name())?;
            match ty {
                ExtendedType::Interface(interface) => {
                    self.check_is_unchecked(schema, "interface", &interface.name)?;
                    self.check_fields_are_unchecked(schema, interface)?;
                }
                ExtendedType::Union(union) => self.check_is_unchecked(schema, "union", &union.name)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// The checker for a field, which has the checks of all factories.
    fn field_checker(
        &self,
        schema: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        let mut checkers = Vec::new();
        for factory in &self.checker_factories {
            checkers.extend(factory.checker_executor_for_field(schema, type_name, field_name)?);
        }
        Ok(combine(checkers))
    }

    /// The checker for a type, which has the checks of all factories.
    fn type_checker(&self, schema: &EngineSchema, type_name: &str) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        let mut checkers = Vec::new();
        for factory in &self.checker_factories {
            checkers.extend(factory.checker_executor_for_type(schema, type_name)?);
        }
        Ok(combine(checkers))
    }

    /// Fails if the type groups mutations and has a checker.
    fn check_is_no_checked_namespace(&self, schema: &EngineSchema, type_name: &str) -> Result<(), Error> {
        if !schema.is_mutation_namespace_type(type_name) || self.type_checker(schema, type_name)?.is_none() {
            return Ok(());
        }
        // The object of a type is only checked once the field has it, and its fields have started by then.
        Err(InvalidArgumentError(format!(
            "The access check for the type {type_name} would only run after its mutations. Check the field that \
             leads to it, or its fields, instead."
        ))
        .into())
    }

    /// Fails if an interface or a union has a checker. `kind` says which of them it is.
    fn check_is_unchecked(&self, schema: &EngineSchema, kind: &str, type_name: &str) -> Result<(), Error> {
        if self.type_checker(schema, type_name)?.is_some() {
            return Err(never_runs(&format!("the {kind} {type_name}"), "Check its object types instead."));
        }
        Ok(())
    }

    /// Fails if a field of the interface has a checker.
    fn check_fields_are_unchecked(&self, schema: &EngineSchema, interface: &InterfaceType) -> Result<(), Error> {
        let name = &interface.name;
        for field in interface.fields.keys() {
            if self.field_checker(schema, name, field)?.is_some() {
                let what = format!("the field {name}.{field} of an interface");
                return Err(never_runs(&what, "Check the field of its object types instead."));
            }
        }
        Ok(())
    }
}

/// The error for a checker that the engine would never call. `instead` says what to do about it.
fn never_runs(what: &str, instead: &str) -> Error {
    InvalidArgumentError(format!("The access check for {what} would never run. {instead}")).into()
}

/// The registry with a dispatcher for each executor.
fn new_registry(
    resolvers: &CollectedResolvers,
    field_checkers: &FieldCheckers,
    type_checkers: &TypeCheckers,
) -> Result<DispatcherRegistry, Error> {
    let mut registry = DispatcherRegistry::default();
    for (coordinate, executor) in &resolvers.fields {
        let dispatcher = FieldResolverDispatcher::new(executor.clone())?;
        registry.field_resolvers.insert(coordinate.clone(), Arc::new(dispatcher));
    }
    for (type_name, executor) in &resolvers.nodes {
        let dispatcher = NodeResolverDispatcher::new(executor.clone());
        registry.node_resolvers.insert(type_name.clone(), Arc::new(dispatcher));
    }
    for (coordinate, executor) in field_checkers {
        let dispatcher = CheckerDispatcher::new(executor.clone());
        registry.field_checkers.insert(coordinate.clone(), Arc::new(dispatcher));
    }
    for (type_name, executor) in type_checkers {
        let dispatcher = CheckerDispatcher::new(executor.clone());
        registry.type_checkers.insert(type_name.clone(), Arc::new(dispatcher));
    }
    Ok(registry)
}

/// The executors that one module created.
struct LoadedModule<'a> {
    /// For error messages.
    module: &'a ModuleResolvers,
    /// Whether the module comes with CortenQL.
    is_builtin: bool,
    fields: Vec<ResolverOfField>,
    nodes: Vec<ResolverOfNode>,
}

/// Creates the executors of the modules. Leaves out a module that fails with a `ModuleError`.
fn load_modules<'a>(
    modules: &'a [ModuleResolvers],
    is_builtin: bool,
    schema: &EngineSchema,
) -> Result<Vec<LoadedModule<'a>>, Error> {
    let mut loaded = Vec::with_capacity(modules.len());
    for module in modules {
        let fields = module.field_resolver_executors(schema);
        let executors = fields.and_then(|fields| Ok((fields, module.node_resolver_executors(schema)?)));
        let (fields, nodes) = match executors {
            Err(error) if error.is::<ModuleError>() => {
                warn!("Could not bootstrap {module}: {error:?}");
                continue;
            }
            executors => executors?,
        };
        if fields.is_empty() && nodes.is_empty() {
            warn!("Bootstrapping {module} did not contribute any executors");
        }
        loaded.push(LoadedModule { module, is_builtin, fields, nodes });
    }
    Ok(loaded)
}

/// Fails if two modules have a resolver for the same field or node. A module has checked its own already.
fn check_unique_resolvers(modules: &[LoadedModule]) -> Result<(), Error> {
    // Where the resolver of each field and node comes from.
    let (mut field_origins, mut node_origins) = (HashMap::new(), HashMap::new());
    for LoadedModule { module, is_builtin, fields, nodes } in modules {
        for ResolverOfField { coordinate, executor } in fields {
            let origin = format!("{module} [{}]", executor.metadata().name);
            if let Some(previous) = field_origins.insert(coordinate, origin.clone()) {
                return Err(duplicate(&format!("field resolver for {coordinate}"), &previous, &origin, *is_builtin));
            }
        }
        for ResolverOfNode { type_name, executor } in nodes {
            let origin = format!("{module} [{}]", executor.metadata().name);
            if let Some(previous) = node_origins.insert(type_name, origin.clone()) {
                return Err(duplicate(&format!("node resolver for {type_name}"), &previous, &origin, *is_builtin));
            }
        }
    }
    Ok(())
}

/// The error for two resolvers of one field or node. It names both, and says so if a built-in module is the second.
fn duplicate(description: &str, previous: &str, origin: &str, is_builtin: bool) -> Error {
    let message = if is_builtin {
        format!(
            "Cannot replace built-in {description}: registration from {previous} conflicts with built-in \
             registration from {origin}."
        )
    } else {
        format!("Duplicate {description}: registrations from {previous} and {origin}.")
    };
    InvalidArgumentError(message).into()
}

/// The executors of all modules. There is one for each field and node.
struct CollectedResolvers {
    /// The field resolvers of all modules.
    fields: FieldResolvers,
    /// The node resolvers of all modules.
    nodes: NodeResolvers,
}
impl CollectedResolvers {
    /// Puts the executors of the modules together.
    fn of(modules: Vec<LoadedModule>) -> Self {
        let (mut fields, mut nodes) = (IndexMap::default(), IndexMap::default());
        for module in modules {
            for ResolverOfField { coordinate, executor } in module.fields {
                fields.insert(coordinate, executor);
            }
            for ResolverOfNode { type_name, executor } in module.nodes {
                nodes.insert(type_name, executor);
            }
        }
        Self { fields, nodes }
    }
}
