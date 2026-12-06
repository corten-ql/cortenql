//! Keeps query plans for the next request.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use apollo_compiler::ast::{self, Document};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::Name;
use metrics::{Key, Label, Level, Metadata, Recorder};
use moka::notification::RemovalCause;
use moka::sync::Cache;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::query_plan_execution_condition::{always_execute, QueryPlanExecutionCondition};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::ast_node::AstNode;
use vd_shared_graphql::parsed_selections::ParsedSelections;

use super::factory::{
    build_document_plan, build_selections_plan, build_top_level_required_plan, DocumentKey, Parameters,
    QueryPlanFactory, RequiredPlans,
};
use super::QueryPlan;

pub const DEFAULT_MAXIMUM_SIZE: u64 = 5_000;

/// Where metrics go. Kotlin: `MeterRegistry`.
pub type MeterRegistry = Arc<dyn Recorder + Send + Sync>;

/// Builds each plan once and keeps the ones that are used most.
///
/// If several requests need the same new plan, one builds it while the others wait.
pub struct CachedQueryPlanFactory {
    cache: Cache<CacheKey, Arc<QueryPlan>>,
    /// Unlike the cache this has no limit, since an engine has a fixed number of these.
    required_plans: Arc<RequiredPlans>,
    stats: Arc<QueryPlanFactoryStats>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    text: Arc<str>,
    document_key: DocumentKey,
    schema: EngineSchema,
}

impl Default for CachedQueryPlanFactory {
    fn default() -> Self {
        Self::new(None, DEFAULT_MAXIMUM_SIZE)
    }
}

impl CachedQueryPlanFactory {
    pub fn new(meter_registry: Option<MeterRegistry>, maximum_size: u64) -> Self {
        let stats = Arc::new(QueryPlanFactoryStats { meter_registry, ..Default::default() });
        let listener_stats = stats.clone();
        let cache = Cache::builder()
            .max_capacity(maximum_size)
            .eviction_listener(move |_, _, cause| listener_stats.record_removal(cause))
            .build();
        Self { cache, required_plans: Arc::default(), stats }
    }

    pub fn stats(&self) -> &QueryPlanFactoryStats {
        self.cache.run_pending_tasks();
        &self.stats
    }

    fn get_or_build(
        &self,
        key: CacheKey,
        build: impl FnOnce() -> Result<Arc<QueryPlan>, Throwable>,
    ) -> Result<Arc<QueryPlan>, Throwable> {
        let mut is_hit = true;
        let plan = self.cache.try_get_with(key, || {
            is_hit = false;
            self.stats.record_load(build)
        });
        self.stats.record_request(is_hit);
        if !is_hit {
            // The count leaves out new plans until the cache has done its housekeeping.
            self.cache.run_pending_tasks();
            self.stats.record_size(self.cache.entry_count());
        }
        plan.map_err(|error: Arc<Throwable>| (*error).clone())
    }
}

impl QueryPlanFactory for CachedQueryPlanFactory {
    fn build(
        &self,
        parameters: &Parameters,
        document: &Document,
        document_key: Option<DocumentKey>,
        attribution: Option<ExecutionAttribution>,
        use_cache: bool,
    ) -> Result<Arc<QueryPlan>, Throwable> {
        let document_key = document_key.map_or_else(|| DocumentKey::first_of(document), Ok)?;
        let build = || build_document_plan(parameters, document, &document_key, attribution, &self.required_plans);
        if !use_cache {
            return build();
        }
        let (text, schema) = (parameters.query.clone(), parameters.schema.clone());
        self.get_or_build(CacheKey { text, document_key: document_key.clone(), schema }, build)
    }

    fn build_from_parsed_selections(
        &self,
        parameters: &Parameters,
        selections: &ParsedSelections,
        attribution: Option<ExecutionAttribution>,
        execution_condition: Arc<dyn QueryPlanExecutionCondition>,
    ) -> Result<Arc<QueryPlan>, Throwable> {
        let key = CacheKey {
            text: print_with_fragments(selections).into(),
            document_key: DocumentKey::Fragment(format!("subquery:{}", selections.type_name)),
            schema: parameters.schema.clone(),
        };
        // The attribution and the condition are not used to build the plan and not part of the key,
        // so that callers can share plans. Each caller gets its own.
        let cached = self.get_or_build(key, || {
            build_selections_plan(parameters, selections, attribution.clone(), always_execute(), &self.required_plans)
        })?;
        if Arc::ptr_eq(&execution_condition, &cached.execution_condition) && attribution == cached.attribution {
            return Ok(cached);
        }
        Ok(Arc::new(QueryPlan { attribution, execution_condition, ..(*cached).clone() }))
    }

    fn build_from_required_selection_set(
        &self,
        parameters: &Parameters,
        required: &RequiredSelectionSet,
    ) -> Result<Arc<QueryPlan>, Throwable> {
        build_top_level_required_plan(parameters, &self.required_plans, required)
    }
}

/// Upstream leaves out the fragments. Different fragments with one name could then get the same plan.
fn print_with_fragments(selections: &ParsedSelections) -> String {
    fn add_spreads<'a>(selections: &'a [ast::Selection], spreads: &mut IndexSet<&'a Name>) {
        for node in AstNode::SelectionSet(selections).all_children() {
            if let AstNode::FragmentSpread(spread) = node {
                spreads.insert(&spread.fragment_name);
            }
        }
    }
    let print = |selection: &ast::Selection| selection.serialize().no_indent().to_string();
    let mut printed: Vec<_> = selections.selections.iter().map(print).collect();
    let mut spreads = IndexSet::default();
    add_spreads(&selections.selections, &mut spreads);
    let mut next = 0;
    while let Some(name) = spreads.get_index(next).copied() {
        next += 1;
        if let Some(fragment) = selections.fragments.get(name) {
            printed.push(fragment.serialize().no_indent().to_string());
            add_spreads(&fragment.selection_set, &mut spreads);
        }
    }
    printed.join("\n")
}

pub const RESULT_TAG_NAME: &str = "result";
pub const CACHE_REQUESTS_METRIC_NAME: &str = "viaduct.query_plan.cache.requests";
pub const CACHE_LOADS_METRIC_NAME: &str = "viaduct.query_plan.cache.loads";
/// In seconds.
pub const CACHE_LOAD_DURATION_METRIC_NAME: &str = "viaduct.query_plan.cache.load_duration";
pub const CACHE_EVICTIONS_METRIC_NAME: &str = "viaduct.query_plan.cache.evictions";
pub const CACHE_EVICTION_WEIGHT_METRIC_NAME: &str = "viaduct.query_plan.cache.eviction_weight";
pub const CACHE_SIZE_METRIC_NAME: &str = "viaduct.query_plan.cache.size";

/// Counts what happens in the cache, for callers and as metrics.
#[derive(Default)]
pub struct QueryPlanFactoryStats {
    meter_registry: Option<MeterRegistry>,
    hits: AtomicU64,
    misses: AtomicU64,
    evictions: AtomicU64,
}

static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

impl QueryPlanFactoryStats {
    pub fn hit_count(&self) -> u64 {
        self.hits.load(Ordering::Relaxed)
    }
    pub fn miss_count(&self) -> u64 {
        self.misses.load(Ordering::Relaxed)
    }
    #[cfg(test)]
    pub(crate) fn request_count(&self) -> u64 {
        self.hit_count() + self.miss_count()
    }
    #[cfg(test)]
    pub(crate) fn eviction_count(&self) -> u64 {
        self.evictions.load(Ordering::Relaxed)
    }

    fn increment(&self, key: Key) {
        if let Some(registry) = &self.meter_registry {
            registry.register_counter(&key, &METADATA).increment(1);
        }
    }
    fn record_request(&self, is_hit: bool) {
        let (count, result) = if is_hit { (&self.hits, "hit") } else { (&self.misses, "miss") };
        count.fetch_add(1, Ordering::Relaxed);
        self.increment(with_result(CACHE_REQUESTS_METRIC_NAME, result));
    }
    fn record_load<T>(&self, load: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
        let start = Instant::now();
        let loaded = load();
        let duration = start.elapsed();
        let result = if loaded.is_ok() { "success" } else { "failure" };
        self.increment(with_result(CACHE_LOADS_METRIC_NAME, result));
        if let Some(registry) = &self.meter_registry {
            let key = with_result(CACHE_LOAD_DURATION_METRIC_NAME, result);
            registry.register_histogram(&key, &METADATA).record(duration);
        }
        loaded
    }
    fn record_removal(&self, cause: RemovalCause) {
        if cause.was_evicted() {
            self.evictions.fetch_add(1, Ordering::Relaxed);
            self.increment(Key::from_static_name(CACHE_EVICTIONS_METRIC_NAME));
            // Every plan has the weight 1.
            self.increment(Key::from_static_name(CACHE_EVICTION_WEIGHT_METRIC_NAME));
        }
    }
    fn record_size(&self, size: u64) {
        if let Some(registry) = &self.meter_registry {
            let key = Key::from_static_name(CACHE_SIZE_METRIC_NAME);
            registry.register_gauge(&key, &METADATA).set(size as f64);
        }
    }
}

fn with_result(name: &'static str, result: &'static str) -> Key {
    Key::from_parts(name, vec![Label::from_static_parts(RESULT_TAG_NAME, result)])
}
