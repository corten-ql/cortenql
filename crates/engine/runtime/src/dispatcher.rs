//! What the engine calls for fields, nodes and access checks, and where it finds them.
use std::collections::HashMap;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use futures_util::future::{try_join_all, BoxFuture, FutureExt};
use vd_engine_api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use vd_engine_api::checker_metadata::CheckerMetadata;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use vd_engine_api::JsonMap;
use vd_shared_errors::throwable::Throwable;

/// Creates the object that a resolver or a checker reads its required selections from.
pub trait EngineObjectDataFactory: Send + Sync {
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
    fn has_required_selection_sets(&self) -> bool {
        self.object_selection_set().is_some() || self.query_selection_set().is_some()
    }
    fn resolver_metadata(&self) -> &ResolverMetadata;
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
    fn resolver_metadata(&self) -> &ResolverMetadata;
    /// Whether the result depends on what is selected on the node.
    fn is_selective(&self) -> bool;
    fn is_batching(&self) -> bool;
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
    fn executor(&self) -> &Arc<dyn CheckerExecutor>;
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        self.executor().required_selection_sets()
    }
    fn checker_metadata(&self) -> Option<&CheckerMetadata> {
        self.executor().checker_metadata()
    }
    /// The factories have the same keys as the required selection sets.
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn EngineObjectDataFactory>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>>;
}

pub struct CheckerDispatcherImpl {
    executor: Arc<dyn CheckerExecutor>,
}
impl CheckerDispatcherImpl {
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
            let create = object_data.iter().map(|(key, factory)| async move {
                Ok::<_, Throwable>((key.clone(), factory.create(None).await?))
            });
            let object_data = try_join_all(create).await?.into_iter().collect();
            self.executor.execute(arguments, &object_data, context, checker_type).await
        }
        .boxed()
    }
}

type RequiredSelections = Vec<Arc<RequiredSelectionSet>>;

/// Finds the selections that resolvers and checkers require. Unknown names require nothing.
pub trait RequiredSelectionSetRegistry: Send + Sync {
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> RequiredSelections;
    fn for_type_checker(&self, type_name: &str) -> RequiredSelections;
    /// Those of the resolver, followed by those of the checker.
    fn for_field(&self, type_name: &str, field_name: &str) -> RequiredSelections {
        let mut all = self.for_field_resolver(type_name, field_name);
        all.extend(self.for_field_checker(type_name, field_name));
        all
    }
}

/// Finds the dispatchers. Kotlin: `DispatcherRegistry.Impl`. The default has none.
#[derive(Default)]
pub struct DispatcherRegistry {
    pub field_resolvers: HashMap<Coordinate, Arc<dyn FieldResolverDispatcher>>,
    pub node_resolvers: HashMap<String, Arc<dyn NodeResolverDispatcher>>,
    pub field_checkers: HashMap<Coordinate, Arc<dyn CheckerDispatcher>>,
    pub type_checkers: HashMap<String, Arc<dyn CheckerDispatcher>>,
}
impl DispatcherRegistry {
    pub fn field_resolver(&self, type_name: &str, field_name: &str) -> Option<&Arc<dyn FieldResolverDispatcher>> {
        self.field_resolvers.get(&(type_name.to_owned(), field_name.to_owned()))
    }
    pub fn field_checker(&self, type_name: &str, field_name: &str) -> Option<&Arc<dyn CheckerDispatcher>> {
        self.field_checkers.get(&(type_name.to_owned(), field_name.to_owned()))
    }
    pub fn node_resolver(&self, type_name: &str) -> Option<&Arc<dyn NodeResolverDispatcher>> {
        self.node_resolvers.get(type_name)
    }
    pub fn type_checker(&self, type_name: &str) -> Option<&Arc<dyn CheckerDispatcher>> {
        self.type_checkers.get(type_name)
    }
    pub fn is_empty(&self) -> bool {
        self.field_resolvers.is_empty()
            && self.node_resolvers.is_empty()
            && self.field_checkers.is_empty()
            && self.type_checkers.is_empty()
    }
}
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
