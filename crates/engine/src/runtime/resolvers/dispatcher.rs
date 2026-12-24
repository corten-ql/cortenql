//! What the engine calls for fields, nodes and access checks, and where it finds them.
//!
//! A dispatcher wraps one executor of a tenant module and hides how it is called (directly, or through a data
//! loader). The [`DispatcherRegistry`] of a schema maps coordinates and type names to dispatchers. It is built at
//! startup by `module_loading` and read by execution and, as a [`RequiredSelectionSetRegistry`], by the planner.
use std::collections::HashMap;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{try_join_all, BoxFuture, FutureExt};

use crate::api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use crate::api::checker_metadata::CheckerMetadata;
use crate::api::checker_result::CheckerResult;
use crate::api::coordinate::Coordinate;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::JsonMap;

/// Creates the object that a resolver or a checker reads its required selections from.
pub trait EngineObjectDataFactory: Send + Sync {
    /// Waits for the required selections and returns them as an object that can be read synchronously.
    ///
    /// The context is there if the reads should be instrumented.
    fn create<'a>(
        &'a self,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;
}

/// Runs the resolver of a field.
pub trait FieldResolverDispatcher: Send + Sync {
    /// The selections that the resolver requires on its parent object.
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>>;
    /// The selections that the resolver requires on the query type.
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>>;
    /// Whether the result depends on what is selected on the field.
    fn is_selective(&self) -> bool;
    /// Whether the resolver requires selections on its parent object or on the query type.
    fn has_required_selection_sets(&self) -> bool {
        self.object_selection_set().is_some() || self.query_selection_set().is_some()
    }
    /// Describes the resolver for instrumentation and error reports.
    fn resolver_metadata(&self) -> &ResolverMetadata;
    /// Runs the resolver for one field of one object and returns its value.
    ///
    /// `object_value` and `query_value` create the data for the required selections, and are only used if the resolver
    /// reads them. `selections` is what the operation selects on the field, or `None` if its type has no fields.
    /// `Err` is the failure of the resolver or of the machinery around it.
    fn resolve<'a>(
        &'a self,
        arguments: JsonMap,
        object_value: Arc<dyn EngineObjectDataFactory>,
        query_value: Arc<dyn EngineObjectDataFactory>,
        selections: Option<Arc<dyn EngineSelectionSet>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<EngineValue, Throwable>>;
}

/// Runs the resolver of a node type.
pub trait NodeResolverDispatcher: Send + Sync {
    /// Describes the resolver for instrumentation and error reports.
    fn resolver_metadata(&self) -> &ResolverMetadata;
    /// Whether the result depends on what is selected on the node.
    fn is_selective(&self) -> bool;
    /// Whether the resolver takes several ids in one call. Otherwise each id is resolved right away.
    fn is_batching(&self) -> bool;
    /// Resolves the node with the global id `id`, with at least the fields in `selections`.
    fn resolve<'a>(
        &'a self,
        id: &'a str,
        selections: Arc<dyn EngineSelectionSet>,
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn EngineObjectData>, Throwable>>;
}

/// Runs the access check of a field or a type.
pub trait CheckerDispatcher: Send + Sync {
    /// The checker that this dispatcher runs.
    fn executor(&self) -> &Arc<dyn CheckerExecutor>;
    /// The selections that the checker requires, by the key that it reads them under.
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        self.executor().required_selection_sets()
    }
    /// Describes the checker for instrumentation, if it provides that.
    fn checker_metadata(&self) -> Option<&CheckerMetadata> {
        self.executor().checker_metadata()
    }
    /// Runs the check. `Err` is a failure to run it, not a denial: a denial is in the `CheckerResult`.
    ///
    /// `object_data` has the same keys as the required selection sets.
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn EngineObjectDataFactory>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>>;
}

/// Runs a checker directly: it creates all required data at once, and then calls the executor.
pub struct CheckerDispatcherImpl {
    executor: Arc<dyn CheckerExecutor>,
}
impl CheckerDispatcherImpl {
    /// Wraps `executor`.
    pub fn new(executor: Arc<dyn CheckerExecutor>) -> Self {
        Self { executor }
    }
}
impl CheckerDispatcher for CheckerDispatcherImpl {
    fn executor(&self) -> &Arc<dyn CheckerExecutor> {
        &self.executor
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn EngineObjectDataFactory>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>> {
        async move {
            let create = object_data
                .iter()
                .map(|(key, factory)| async move { Ok::<_, Throwable>((key.clone(), factory.create(None).await?)) });
            let object_data = try_join_all(create).await?.into_iter().collect();
            self.executor.execute(arguments, &object_data, context, checker_type).await
        }
        .boxed()
    }
}

/// The required selection sets of one resolver or checker.
type RequiredSelections = Vec<Arc<RequiredSelectionSet>>;

/// Finds the selections that resolvers and checkers require. Unknown names require nothing.
pub trait RequiredSelectionSetRegistry: Send + Sync {
    /// The object and the query selections of the resolver of the field, in that order.
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    /// All selections that the checker of the field requires.
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    /// All selections that the checker of the type requires.
    fn for_type_checker(&self, type_name: &str) -> RequiredSelections;
    /// Those of the resolver, followed by those of the checker.
    fn for_field(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        let mut all = self.for_field_resolver(type_name, field_name);
        all.extend(self.for_field_checker(type_name, field_name));
        all
    }
}

/// Values by the coordinate (type name, field name) of a field.
///
/// Execution looks up every field of every object here. A map with a [`Coordinate`] as its key would need two new
/// strings for each lookup, so this has a map of the fields for each type.
#[derive(Clone)]
pub struct ByCoordinate<T>(HashMap<String, HashMap<String, T>>);
impl<T> Default for ByCoordinate<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}
impl<T> ByCoordinate<T> {
    /// Sets the value of a field, and replaces the one that it had.
    pub fn insert(&mut self, (type_name, field_name): Coordinate, value: T) {
        self.0.entry(type_name).or_default().insert(field_name, value);
    }
    /// The value of the field, if it has one.
    pub fn get(&self, type_name: &str, field_name: &str) -> Option<&T> {
        self.0.get(type_name)?.get(field_name)
    }
    /// The number of fields that have a value.
    pub fn len(&self) -> usize {
        self.0.values().map(HashMap::len).sum()
    }
    /// Whether no field has a value.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Finds the dispatchers. Kotlin: `DispatcherRegistry.Impl`. The default has none.
#[derive(Default)]
pub struct DispatcherRegistry {
    /// Resolvers by the coordinate of their field.
    pub field_resolvers: ByCoordinate<Arc<dyn FieldResolverDispatcher>>,
    /// Node resolvers by the name of their node type.
    pub node_resolvers: HashMap<String, Arc<dyn NodeResolverDispatcher>>,
    /// Checkers by the coordinate of the field that they guard.
    pub field_checkers: ByCoordinate<Arc<dyn CheckerDispatcher>>,
    /// Checkers by the name of the type that they guard.
    pub type_checkers: HashMap<String, Arc<dyn CheckerDispatcher>>,
}
impl DispatcherRegistry {
    /// The resolver of the field, if it has one.
    pub fn field_resolver(&self, type_name: &str, field_name: &str) -> Option<&Arc<dyn FieldResolverDispatcher>> {
        self.field_resolvers.get(type_name, field_name)
    }
    /// The checker of the field, if it has one.
    pub fn field_checker(&self, type_name: &str, field_name: &str) -> Option<&Arc<dyn CheckerDispatcher>> {
        self.field_checkers.get(type_name, field_name)
    }
    /// The node resolver of the type, if it has one.
    pub fn node_resolver(&self, type_name: &str) -> Option<&Arc<dyn NodeResolverDispatcher>> {
        self.node_resolvers.get(type_name)
    }
    /// The checker of the type, if it has one.
    pub fn type_checker(&self, type_name: &str) -> Option<&Arc<dyn CheckerDispatcher>> {
        self.type_checkers.get(type_name)
    }
    /// Whether there is no resolver and no checker at all.
    pub fn is_empty(&self) -> bool {
        self.field_resolvers.is_empty()
            && self.node_resolvers.is_empty()
            && self.field_checkers.is_empty()
            && self.type_checkers.is_empty()
    }
}
/// All selection sets of a checker, without the entries that have none.
fn required_by_checker(checker: Option<&Arc<dyn CheckerDispatcher>>) -> RequiredSelections {
    checker.into_iter().flat_map(|checker| checker.required_selection_sets().values().flatten()).cloned().collect()
}
impl RequiredSelectionSetRegistry for DispatcherRegistry {
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        let Some(resolver) = self.field_resolver(type_name, field_name) else { return Vec::new() };
        resolver.object_selection_set().into_iter().chain(resolver.query_selection_set()).cloned().collect()
    }
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        required_by_checker(self.field_checker(type_name, field_name))
    }
    fn for_type_checker(&self, type_name: &str) -> RequiredSelections {
        required_by_checker(self.type_checker(type_name))
    }
}
