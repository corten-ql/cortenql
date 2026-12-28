//! What the engine calls for fields, nodes and access checks, and where it finds them.
//!
//! A dispatcher wraps one executor of a module and hides how it is called (directly, or through a data
//! loader). The [`DispatcherRegistry`] of a schema maps coordinates and type names to dispatchers. It is built at
//! startup by `module_loading` and read by execution and, as a [`RequiredSelectionSetRegistry`], by the planner.
use std::collections::HashMap;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::exceptions::result_of_module_call_async;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{try_join_all, BoxFuture};

use crate::api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use crate::api::checker_result::CheckerResult;
use crate::api::coordinate::Coordinate;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::JsonMap;
use crate::runtime::resolvers::loaders::{FieldResolverDispatcher, NodeResolverDispatcher};

/// Creates the object that a resolver or a checker reads its required selections from.
pub trait EngineObjectDataFactory: Send + Sync {
    /// Waits for the required selections and returns them as an object that can be read synchronously.
    fn create(&self) -> BoxFuture<'_, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;
    /// The object, if there is nothing to wait for.
    fn known(&self) -> Option<&Arc<dyn SyncEngineObjectData>> {
        None
    }
}

/// Runs the access check of a field or a type: it creates all required data at once, and then calls the executor. A panic
/// of the executor is a failed check, so it denies access to what it guards and not the whole request.
pub struct CheckerDispatcher {
    executor: Arc<dyn CheckerExecutor>,
}
impl CheckerDispatcher {
    /// Wraps `executor`.
    pub fn new(executor: Arc<dyn CheckerExecutor>) -> Self {
        Self { executor }
    }
    /// The selections that the checker requires, by the key that it reads them under.
    pub fn required_selection_sets(&self) -> &CheckerSelectionSets {
        self.executor.required_selection_sets()
    }
    /// Runs the check. `Err` is a failure to run it, not a denial: a denial is in the `CheckerResult`.
    ///
    /// `object_data` has the same keys as the required selection sets.
    pub async fn execute(
        &self,
        arguments: &JsonMap,
        object_data: &IndexMap<String, Arc<dyn EngineObjectDataFactory>>,
        context: &Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> Result<CheckerResult, Throwable> {
        let create = object_data
            .iter()
            .map(|(key, factory)| async move { Ok::<_, Throwable>((key.clone(), factory.create().await?)) });
        let object_data = try_join_all(create).await?.into_iter().collect();
        // The inner block also covers a checker that panics before it returns its future.
        result_of_module_call_async(async {
            self.executor.execute(arguments, &object_data, context, checker_type).await
        })
        .await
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
    pub field_resolvers: ByCoordinate<Arc<FieldResolverDispatcher>>,
    /// Node resolvers by the name of their node type.
    pub node_resolvers: HashMap<String, Arc<NodeResolverDispatcher>>,
    /// Checkers by the coordinate of the field that they guard.
    pub field_checkers: ByCoordinate<Arc<CheckerDispatcher>>,
    /// Checkers by the name of the type that they guard.
    pub type_checkers: HashMap<String, Arc<CheckerDispatcher>>,
}
impl DispatcherRegistry {
    /// The resolver of the field, if it has one.
    pub fn field_resolver(&self, type_name: &str, field_name: &str) -> Option<&Arc<FieldResolverDispatcher>> {
        self.field_resolvers.get(type_name, field_name)
    }
    /// The checker of the field, if it has one.
    pub fn field_checker(&self, type_name: &str, field_name: &str) -> Option<&Arc<CheckerDispatcher>> {
        self.field_checkers.get(type_name, field_name)
    }
    /// The node resolver of the type, if it has one.
    pub fn node_resolver(&self, type_name: &str) -> Option<&Arc<NodeResolverDispatcher>> {
        self.node_resolvers.get(type_name)
    }
    /// The checker of the type, if it has one.
    pub fn type_checker(&self, type_name: &str) -> Option<&Arc<CheckerDispatcher>> {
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
fn required_by_checker(checker: Option<&Arc<CheckerDispatcher>>) -> RequiredSelections {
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
