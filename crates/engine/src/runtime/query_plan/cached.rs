//! Keeps query plans for the next request.
//!
//! The engines of a service get their plans from one [`CachedQueryPlanFactory`]. Plans of
//! documents and subqueries are cached by their text, the definition they are for and the schema,
//! up to a maximum of memory. Plans of required selection sets are kept without a limit and are
//! shared by all plans of the factory. [`QueryPlanFactoryStats`] counts hits, misses and
//! evictions and reports them, with load times and the size of the cache, as metrics.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use apollo_compiler::ast::{self, Definition, Document};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::Name;
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use metrics::{Key, Label, Level, Metadata, Recorder};
use moka::notification::RemovalCause;
use moka::sync::Cache;

use super::factory::{build_document_plan, build_selections_plan, DocumentKey, Parameters, RequiredPlans};
use super::QueryPlan;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::runtime::cache_weight::{plan_weight, text_key, Weighed};

/// How many bytes of plans the default `CachedQueryPlanFactory` keeps: those of about 5,000 small queries.
pub const DEFAULT_MAXIMUM_BYTES: u64 = 128 * 1024 * 1024;

/// Where metrics go. Kotlin: `MeterRegistry`.
pub type MeterRegistry = Arc<dyn Recorder + Send + Sync>;

/// Builds each plan once and keeps the ones that are used most.
///
/// If several requests need the same new plan, one builds it while the others wait.
///
/// It is for engines with the same required selection sets, since those are not part of what
/// identifies a plan.
pub struct CachedQueryPlanFactory {
    /// The plans of documents and subqueries. The least used ones are evicted when it is full.
    cache: Cache<CacheKey, Weighed<Arc<QueryPlan>>>,
    /// Unlike the cache this has no limit, since an engine has a fixed number of these.
    required_plans: Arc<RequiredPlans>,
    /// Shared with the eviction listener of the cache.
    stats: Arc<QueryPlanFactoryStats>,
}

/// What identifies a cached plan.
#[derive(Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    /// Stands for the text of the document, or the printed selections and fragments of a subquery, and for the
    /// definition of the document that the plan is for. For a subquery, that is the type it is on.
    text: [u8; 32],
    schema: EngineSchema,
    /// Clients with different schemas get different plans for the same text.
    client_schema: EngineSchema,
}
impl CacheKey {
    fn new(text: &str, document_key: &DocumentKey, parameters: &Parameters) -> Self {
        let (kind, name) = match document_key {
            DocumentKey::Operation(None) => ("operation", ""),
            DocumentKey::Operation(Some(name)) => ("named operation", name.as_str()),
            DocumentKey::Fragment(name) => ("fragment", name.as_str()),
        };
        let Parameters { schema, client_schema, .. } = parameters;
        Self { text: text_key(&[kind, name, text]), schema: schema.clone(), client_schema: client_schema.clone() }
    }
}

/// A factory without metrics that keeps [`DEFAULT_MAXIMUM_BYTES`] of plans.
impl Default for CachedQueryPlanFactory {
    fn default() -> Self {
        Self::new(None, DEFAULT_MAXIMUM_BYTES)
    }
}

impl CachedQueryPlanFactory {
    /// A factory that keeps plans of documents and subqueries up to about `maximum_bytes`, and reports
    /// metrics to `meter_registry` if there is one. A larger plan is not kept at all.
    pub fn new(meter_registry: Option<MeterRegistry>, maximum_bytes: u64) -> Self {
        let stats = Arc::new(QueryPlanFactoryStats { meter_registry, ..Default::default() });
        let listener_stats = stats.clone();
        let cache = Cache::builder()
            .max_capacity(maximum_bytes)
            .weigher(|_, plan: &Weighed<Arc<QueryPlan>>| plan.weight)
            .eviction_listener(move |_, plan: Weighed<Arc<QueryPlan>>, cause| {
                listener_stats.record_removal(cause, plan.weight)
            })
            .build();
        Self { cache, required_plans: Arc::default(), stats }
    }

    /// The counts so far. Runs the pending housekeeping of the cache first, so that evictions that
    /// are due are counted.
    pub fn stats(&self) -> &QueryPlanFactoryStats {
        self.cache.run_pending_tasks();
        &self.stats
    }

    /// The cached plan for the key, or the one that `build` gives, which is then cached.
    ///
    /// Records a hit or a miss, and after a miss the size of the cache. A failed build is not cached,
    /// and callers that waited for it get the same error. `weigh` says how much memory a new plan takes.
    fn get_or_build(
        &self,
        key: CacheKey,
        weigh: impl FnOnce() -> u32,
        build: impl FnOnce() -> Result<Arc<QueryPlan>, Error>,
    ) -> Result<Arc<QueryPlan>, Error> {
        let mut is_hit = true;
        let plan = self.cache.try_get_with(key, || {
            is_hit = false;
            let plan = self.stats.record_load(build)?;
            Ok(Weighed { value: plan, weight: weigh() })
        });
        self.stats.record_request(is_hit);
        if !is_hit {
            // Until the cache has done its housekeeping, it can be too full, and the count leaves out new plans.
            self.cache.run_pending_tasks();
            self.stats.record_size(self.cache.entry_count());
        }
        plan.map(|weighed| weighed.value).map_err(|error: Arc<Error>| (*error).clone())
    }

    /// The plan for one definition of the document, by default the first operation, or the first
    /// fragment if there is none.
    /// The text in the parameters must be that of the document, since it identifies a cached plan.
    ///
    /// Fails if the definition is not in the document, if the schema has no root type for the
    /// operation, or if a type, field or fragment in the selections does not exist.
    pub fn build(
        &self,
        parameters: &Parameters,
        document: &Document,
        document_key: Option<DocumentKey>,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error> {
        let document_key = document_key.map_or_else(|| DocumentKey::first_of(document), Ok)?;
        let build = || build_document_plan(parameters, document, &document_key, attribution, &self.required_plans);
        let weigh = || {
            let operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
            let selections = operations.map(|operation| &*operation.selection_set);
            plan_weight(&parameters.query, selections, &FragmentDefinitions::of_document(document))
        };
        self.get_or_build(CacheKey::new(&parameters.query, &document_key, parameters), weigh, build)
    }

    /// The plan for the selections that a resolver was given or made, with `fragments` for the
    /// spreads in them. If `@skip` or `@include` leaves out everything, the plan gives an empty object.
    pub fn build_from_selections(
        &self,
        parameters: &Parameters,
        selections: &dyn EngineSelectionSet,
        attribution: Option<ExecutionAttribution>,
        fragments: &FragmentDefinitions,
    ) -> Result<Arc<QueryPlan>, Error> {
        let parsed = ParsedSelections {
            type_name: selections.type_name().to_owned(),
            selections: selections.to_executable_selection_set()?,
            fragments: fragments.clone(),
        };
        self.build_from_parsed_selections(parameters, &parsed, attribution)
    }

    /// The plan for selections on a type, with the fragments they spread, as for a subquery of a
    /// resolver. The plan gets this attribution, not that of the parameters.
    ///
    /// Fails if the type is not an object, interface or union type of the schema.
    pub fn build_from_parsed_selections(
        &self,
        parameters: &Parameters,
        selections: &ParsedSelections,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error> {
        let text = print_with_fragments(selections);
        let document_key = DocumentKey::Fragment(format!("subquery:{}", selections.type_name));
        let key = CacheKey::new(&text, &document_key, parameters);
        // The attribution is not used to build the plan and not part of the key, so that callers can
        // share plans. Each caller gets its own.
        let weigh = || plan_weight(&text, [&*selections.selections], &selections.fragments);
        let cached = self.get_or_build(key, weigh, || {
            build_selections_plan(parameters, selections, attribution.clone(), &self.required_plans)
        })?;
        if attribution == cached.attribution {
            return Ok(cached);
        }
        Ok(Arc::new(QueryPlan { attribution, ..(*cached).clone() }))
    }
}

/// The text that identifies these selections in the cache: the selections, then every fragment
/// that they spread directly or through other fragments.
///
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

/// The label of the request and load metrics that tells how it went: `hit` or `miss` for a
/// request, `success` or `failure` for a load.
pub const RESULT_TAG_NAME: &str = "result";
/// Counter of lookups in the cache, labelled `hit` or `miss`.
pub const CACHE_REQUESTS_METRIC_NAME: &str = "cortenql.query_plan.cache.requests";
/// Counter of plans built after a miss, labelled `success` or `failure`.
pub const CACHE_LOADS_METRIC_NAME: &str = "cortenql.query_plan.cache.loads";
/// Histogram of the time it took to build a plan after a miss, with the same label as the loads.
/// In seconds.
pub const CACHE_LOAD_DURATION_METRIC_NAME: &str = "cortenql.query_plan.cache.load_duration";
/// Counter of plans that were removed to make room.
pub const CACHE_EVICTIONS_METRIC_NAME: &str = "cortenql.query_plan.cache.evictions";
/// Counter of about how many bytes the evicted plans took.
pub const CACHE_EVICTION_WEIGHT_METRIC_NAME: &str = "cortenql.query_plan.cache.eviction_weight";
/// Gauge of the number of cached plans, set after each miss.
pub const CACHE_SIZE_METRIC_NAME: &str = "cortenql.query_plan.cache.size";

/// Counts what happens in the cache, for callers and as metrics.
#[derive(Default)]
pub struct QueryPlanFactoryStats {
    /// Where the metrics go. Without it only the counts below are kept.
    meter_registry: Option<MeterRegistry>,
    hits: AtomicU64,
    misses: AtomicU64,
    evictions: AtomicU64,
}

/// The metadata of every metric of this module.
static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

impl QueryPlanFactoryStats {
    /// How many lookups found a cached plan.
    pub fn hit_count(&self) -> u64 {
        self.hits.load(Ordering::Relaxed)
    }
    /// How many lookups built the plan, also if the build failed. A caller that waited for the build
    /// of another one counts as a hit.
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

    /// Adds one to this counter metric, if there is a registry.
    fn increment(&self, key: Key) {
        if let Some(registry) = &self.meter_registry {
            registry.register_counter(&key, &METADATA).increment(1);
        }
    }
    /// Counts a lookup as a hit or a miss.
    fn record_request(&self, is_hit: bool) {
        let (count, result) = if is_hit { (&self.hits, "hit") } else { (&self.misses, "miss") };
        count.fetch_add(1, Ordering::Relaxed);
        self.increment(with_result(CACHE_REQUESTS_METRIC_NAME, result));
    }
    /// Runs `load` and reports whether it succeeded and how long it took.
    fn record_load<T>(&self, load: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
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
    /// Counts the removal of a plan if the cache evicted it. Other removals are not counted.
    fn record_removal(&self, cause: RemovalCause, weight: u32) {
        if cause.was_evicted() {
            self.evictions.fetch_add(1, Ordering::Relaxed);
            self.increment(Key::from_static_name(CACHE_EVICTIONS_METRIC_NAME));
            if let Some(registry) = &self.meter_registry {
                let key = Key::from_static_name(CACHE_EVICTION_WEIGHT_METRIC_NAME);
                registry.register_counter(&key, &METADATA).increment(weight.into());
            }
        }
    }
    /// Reports the number of cached plans.
    fn record_size(&self, size: u64) {
        if let Some(registry) = &self.meter_registry {
            let key = Key::from_static_name(CACHE_SIZE_METRIC_NAME);
            registry.register_gauge(&key, &METADATA).set(size as f64);
        }
    }
}

/// The key of the metric `name` with the label [`RESULT_TAG_NAME`] set to `result`.
fn with_result(name: &'static str, result: &'static str) -> Key {
    Key::from_parts(name, vec![Label::from_static_parts(RESULT_TAG_NAME, result)])
}
