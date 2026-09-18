// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/NodeDataLoader.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::exclude_from_jacoco_generated_report::ExcludeFromJacocoGeneratedReport;
use vd_shared_dataloader::internal_data_loader::BatchLoaderEnvironment;
use vd_shared_dataloader::internal_data_loader::CacheKeyFn;
use vd_shared_dataloader::internal_data_loader::CacheKeyMatchCandidateFn;
use vd_shared_dataloader::internal_data_loader::CacheKeyMatchFn;
use vd_shared_dataloader::data_loader::DataLoader;
use vd_shared_dataloader::internal_data_loader::DataLoaderOptions;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::fragment::Fragment;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::covers::covers;

// Kotlin line 22
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectiveNodeReuse {
    COVERING,
    EXACT
}

// Kotlin line 31
pub struct NodeDataLoader {
    resolver: NodeResolverExecutor,
    selective_reuse: SelectiveNodeReuse,
    caching_enabled: bool,
    dispatch_strategy: ResolverDispatchStrategy,
    pub cache_key_fn: CacheKeyFn<Selector, Selector>,
    pub cache_key_match_fn: Option<CacheKeyMatchFn<Selector>>,
    pub cache_key_match_candidate_fn: Option<CacheKeyMatchCandidateFn<Selector>>,
}

impl NodeDataLoader {
    pub fn new(resolver: NodeResolverExecutor, selective_reuse: SelectiveNodeReuse, caching_enabled: bool, dispatch_strategy: ResolverDispatchStrategy) -> Self {
        Self { resolver, selective_reuse, caching_enabled, dispatch_strategy, cache_key_fn: todo!("derive property at Kotlin line 61"), cache_key_match_fn: todo!("derive property at Kotlin line 68"), cache_key_match_candidate_fn: todo!("derive property at Kotlin line 75") }
    }

    pub async fn load_by_key(&self, key: Selector, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Result<EngineObjectData> {
        return internal_data_loader.load(key, ResolverInvocationContext::new(context, instrumentation_context)).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 46"));
    }

    pub async fn internal_load(&self, keys: HashSet<Selector>, environment: BatchLoaderEnvironment<Selector>) -> HashMap<Selector, Option<Result<EngineObjectData>>> {
        let invocation = invocation_context_for_batch_load_from_keys(keys, environment);
        return self.resolver.resolve(keys.to_list(), invocation.execution_context, invocation.instrumentation_context);
    }

    pub fn get_data_loader_options(&self) -> DataLoaderOptions { DataLoaderOptions::new(self.caching_enabled) }

    pub fn should_use_immediate_dispatch(&self) -> bool { self.dispatch_strategy.should_dispatch_immediately(self.resolver) }
}

// Kotlin line 83
pub fn covers(receiver: Selector, other: Selector) -> bool {
    if other.id != self.id { return false };
    return self.selections.covers(other.selections, set_of("__typename".to_owned()), set_of("id".to_owned()));
}

// Kotlin line 95
pub struct NonSelectiveCacheMarker {
    pub type_: String,
    pub schema: EngineSchema,
}

impl NonSelectiveCacheMarker {
    pub fn new() -> Self {
        Self { type_: todo!("derive property at Kotlin line 102"), schema: todo!("derive property at Kotlin line 104") }
    }

    pub fn selections(&self) -> Vec<EngineSelection> { todo!("map exception to Result at Kotlin line 106") }

    pub fn traversable_selections(&self) -> Vec<EngineSelection> { todo!("map exception to Result at Kotlin line 108") }

    pub fn to_selection_set(&self) -> SelectionSet { todo!("map exception to Result at Kotlin line 110") }

    pub fn add_variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 112") }

    pub fn to_fragment(&self) -> Fragment { todo!("map exception to Result at Kotlin line 114") }

    pub fn to_nodelike_selection_set(&self, node_field_name: String, arguments: Vec<Argument>) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 119") }

    pub fn print_as_field_set(&self) -> String { todo!("map exception to Result at Kotlin line 121") }

    pub fn contains_field(&self, type_: String, field: String) -> bool { todo!("map exception to Result at Kotlin line 126") }

    pub fn contains_selection(&self, type_: String, selection_name: String) -> bool { todo!("map exception to Result at Kotlin line 131") }

    pub fn resolve_selection(&self, type_: String, selection_name: String) -> EngineSelection { todo!("map exception to Result at Kotlin line 136") }

    pub fn requests_type(&self, type_: String) -> bool { todo!("map exception to Result at Kotlin line 138") }

    pub fn selection_set_for_field(&self, type_: String, field: String) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 143") }

    pub fn selection_set_for_selection(&self, type_: String, selection_name: String) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 148") }

    pub fn selection_set_for_type(&self, type_: String) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 150") }

    pub fn is_empty(&self) -> bool { todo!("map exception to Result at Kotlin line 152") }

    pub fn is_transitively_empty(&self) -> bool { todo!("map exception to Result at Kotlin line 154") }

    pub fn arguments_of_selection(&self, type_: String, selection_name: String) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("map exception to Result at Kotlin line 159") }
}
