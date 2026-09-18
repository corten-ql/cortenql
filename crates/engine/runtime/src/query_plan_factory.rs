// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/QueryPlanFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::coordinate::gj;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::constraints::Constraints;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_shared_graphql::graph_ql_oss_extensions::as_named_element;
use vd_shared_graphql::value_extensions::collect_variable_definitions;
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 53
pub trait QueryPlanFactory {
    async fn build(&self, parameters: Parameters, document: Document, document_key: Option<DocumentKey>, attribution: Option<ExecutionAttribution>, rss_build_context: Option<RssBuildContext>, use_cache: bool) -> QueryPlan;
    async fn build_from_parsed_selections(&self, parameters: Parameters, parsed_selections: ParsedSelections, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, rss_build_context: Option<RssBuildContext>) -> QueryPlan;
    async fn build_from_required_selection_set(&self, parameters: Parameters, rss: RequiredSelectionSet) -> QueryPlan;
    async fn build_from_selections(&self, parameters: Parameters, rss: EngineSelectionSet, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, fragments_by_name: HashMap<String, GJFragmentDefinition>) -> QueryPlan {
        if rss.is_empty() {
            todo!("map exception to Result at Kotlin line 113");
        };
        return build_from_parsed_selections(parameters, ParsedSelections::new(rss.type_, rss.to_selection_set(), fragments_by_name), attribution, execution_condition);
    }
}

pub struct QueryPlanFactory_Default {

}

impl QueryPlanFactory_Default {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn build(&self, parameters: Parameters, document: Document, document_key: Option<DocumentKey>, attribution: Option<ExecutionAttribution>, rss_build_context: Option<RssBuildContext>, use_cache: bool) -> QueryPlan {
        let fragments_by_name = NodeUtil::get_fragments_by_name(document);
        let doc_key = resolve_document_key(document, document_key);
        todo!("translate DestructuringDeclaration at Kotlin line 140");
        return QueryPlanBuilder::new(parameters, fragments_by_name, vec![], rss_build_context.unwrap_or_else(|| RssBuildContext::new(ConcurrentHashMap::new())))::build(selection_set, parent_type, attribution, parameters.execution_condition);
    }

    pub async fn build_from_parsed_selections(&self, parameters: Parameters, parsed_selections: ParsedSelections, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, rss_build_context: Option<RssBuildContext>) -> QueryPlan {
        let gj_selection_set = parsed_selections.selections;
        todo!("translate CallExpression at Kotlin line 174");
        let parent_type = parameters.schema.schema.get_type_as(parsed_selections.type_name);
        return QueryPlanBuilder::new(parameters.copy(parsed_selections.print_as_field_set(), execution_condition), parsed_selections.fragment_map, vec![], rss_build_context.unwrap_or_else(|| RssBuildContext::new(ConcurrentHashMap::new())))::build(gj_selection_set, parent_type, attribution, execution_condition);
    }

    pub async fn build_from_required_selection_set(&self, parameters: Parameters, rss: RequiredSelectionSet) -> QueryPlan { todo!("translate CallExpression at Kotlin line 190") }

    fn get_parent_type_from_definition(&self, parameters: Parameters, definition: KotlinAny) -> GraphQLCompositeType {
        return todo!("translate WhenExpression at Kotlin line 205");
    }
}

pub struct QueryPlanFactory_Cached {
    underlying: QueryPlanFactory,
    stats: QueryPlanFactoryStats,
    pub maximum_size: i64,
    cache: Inferred,
    synchronous_cache: Inferred,
    pub cache_stats: CacheStats,
    rss_plan_cache: Inferred,
}

impl QueryPlanFactory_Cached {
    pub fn new(underlying: QueryPlanFactory, stats: QueryPlanFactoryStats, maximum_size: i64) -> Self {
        Self { underlying, stats, maximum_size, cache: Caffeine::new_builder()::maximum_size(maximum_size)::todo!("translate CallExpression at Kotlin line 260")::executor(query_plan_builder_executor)::build_async(), synchronous_cache: self.cache.synchronous(), cache_stats: todo!("derive property at Kotlin line 273"), rss_plan_cache: ConcurrentHashMap::new() }
    }

    pub async fn build(&self, parameters: Parameters, document: Document, document_key: Option<DocumentKey>, attribution: Option<ExecutionAttribution>, rss_build_context: Option<RssBuildContext>, use_cache: bool) -> QueryPlan {
        if !use_cache {
            return todo!("translate CallExpression at Kotlin line 299");
        };
        let resolved_key = resolve_document_key(document, document_key);
        let cache_key = CacheKey::new(parameters.query, resolved_key, parameters.schema.hash_code());
        return self.cache.todo!("translate CallExpression at Kotlin line 309").await_();
    }

    pub async fn build_from_parsed_selections(&self, parameters: Parameters, parsed_selections: ParsedSelections, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, rss_build_context: Option<RssBuildContext>) -> QueryPlan {
        let query_text = parsed_selections.print_as_field_set();
        let cache_key = CacheKey::new(query_text, DocumentKey::Fragment::new(todo!("translate StringTemplateExpression at Kotlin line 326")), parameters.schema.hash_code());
        let cached = self.cache.todo!("translate CallExpression at Kotlin line 333").await_();
        return if todo!("translate BinaryExpression at Kotlin line 342") && cached.attribution == attribution {
            cached;
        } else {
            cached.copy(execution_condition, attribution);
        };
    }

    pub async fn build_from_required_selection_set(&self, parameters: Parameters, rss: RequiredSelectionSet) -> QueryPlan { todo!("translate CallExpression at Kotlin line 354") }
}

pub struct QueryPlanFactory_Cached_Companion {
    pub default_maximum_size: i64,
    query_plan_builder_executor: Inferred,
    query_plan_builder_dispatcher: Inferred,
}

impl QueryPlanFactory_Cached_Companion {
    pub fn new() -> Self {
        Self { default_maximum_size: 5_000i64, query_plan_builder_executor: Executors::todo!("translate CallExpression at Kotlin line 242"), query_plan_builder_dispatcher: self.query_plan_builder_executor.as_coroutine_dispatcher() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlanFactory_Cached_CacheKey {
    pub document_text: String,
    pub document_key: DocumentKey,
    pub schema_hash_code: i32,
}

impl QueryPlanFactory_Cached_CacheKey {
    pub fn new(document_text: String, document_key: DocumentKey, schema_hash_code: i32) -> Self {
        Self { document_text, document_key, schema_hash_code }
    }
}

// Kotlin line 360
pub struct QueryPlanFactoryStats {
    pub meter_registry: Option<MeterRegistry>,
    delegate: Inferred,
    hit_counter: Inferred,
    miss_counter: Inferred,
    load_success_counter: Inferred,
    load_failure_counter: Inferred,
    load_success_timer: Inferred,
    load_failure_timer: Inferred,
    eviction_counter: Inferred,
    eviction_weight_counter: Inferred,
}

impl QueryPlanFactoryStats {
    pub fn new(meter_registry: Option<MeterRegistry>) -> Self {
        Self { meter_registry, delegate: ConcurrentStatsCounter::new(), hit_counter: todo!("translate SafeQualifiedExpression at Kotlin line 375"), miss_counter: todo!("translate SafeQualifiedExpression at Kotlin line 380"), load_success_counter: todo!("translate SafeQualifiedExpression at Kotlin line 385"), load_failure_counter: todo!("translate SafeQualifiedExpression at Kotlin line 390"), load_success_timer: todo!("translate SafeQualifiedExpression at Kotlin line 395"), load_failure_timer: todo!("translate SafeQualifiedExpression at Kotlin line 400"), eviction_counter: todo!("translate SafeQualifiedExpression at Kotlin line 405"), eviction_weight_counter: todo!("translate SafeQualifiedExpression at Kotlin line 408") }
    }

    pub fn record_hits(&self, count: i32) {
        self.delegate.record_hits(count);
        todo!("translate SafeQualifiedExpression at Kotlin line 414");
    }

    pub fn record_misses(&self, count: i32) {
        self.delegate.record_misses(count);
        todo!("translate SafeQualifiedExpression at Kotlin line 419");
    }

    pub fn record_load_success(&self, load_time: i64) {
        self.delegate.record_load_success(load_time);
        todo!("translate SafeQualifiedExpression at Kotlin line 424");
        todo!("translate SafeQualifiedExpression at Kotlin line 425");
    }

    pub fn record_load_failure(&self, load_time: i64) {
        self.delegate.record_load_failure(load_time);
        todo!("translate SafeQualifiedExpression at Kotlin line 430");
        todo!("translate SafeQualifiedExpression at Kotlin line 431");
    }

    pub fn record_eviction(&self) {
        self.delegate.record_eviction(1, RemovalCause::size);
        todo!("translate SafeQualifiedExpression at Kotlin line 437");
    }

    pub fn record_eviction(&self, weight: i32) {
        self.delegate.record_eviction(weight, RemovalCause::size);
        todo!("translate SafeQualifiedExpression at Kotlin line 443");
        todo!("translate SafeQualifiedExpression at Kotlin line 444");
    }

    pub fn record_eviction(&self, weight: i32, cause: RemovalCause) {
        self.delegate.record_eviction(weight, cause);
        todo!("translate SafeQualifiedExpression at Kotlin line 452");
        todo!("translate SafeQualifiedExpression at Kotlin line 453");
    }

    pub fn snapshot(&self) -> CacheStats { self.delegate.snapshot() }
}

pub struct QueryPlanFactoryStats_Companion {
    pub result_tag_name: String,
    cache_metric_name_prefix: String,
    pub cache_requests_metric_name: String,
    pub cache_loads_metric_name: String,
    pub cache_load_duration_metric_name: String,
    pub cache_evictions_metric_name: String,
    pub cache_eviction_weight_metric_name: String,
    pub cache_size_metric_name: String,
}

impl QueryPlanFactoryStats_Companion {
    pub fn new() -> Self {
        Self { result_tag_name: "result".to_owned(), cache_metric_name_prefix: "viaduct.query_plan.cache".to_owned(), cache_requests_metric_name: format!("{}.requests", self.cache_metric_name_prefix), cache_loads_metric_name: format!("{}.loads", self.cache_metric_name_prefix), cache_load_duration_metric_name: format!("{}.load_duration", self.cache_metric_name_prefix), cache_evictions_metric_name: format!("{}.evictions", self.cache_metric_name_prefix), cache_eviction_weight_metric_name: format!("{}.eviction_weight", self.cache_metric_name_prefix), cache_size_metric_name: format!("{}.size", self.cache_metric_name_prefix) }
    }
}

// Kotlin line 459
pub struct QueryPlanBuilder {
    parameters: Parameters,
    fragments_by_name: HashMap<String, GJFragmentDefinition>,
    variables_resolvers: Vec<VariablesResolver>,
    rss_build_context: RssBuildContext,
    variable_to_resolver: Inferred,
    all_fragments: Inferred,
    retained_fragments: Inferred,
    field_type_child_plans: Inferred,
    built: bool,
}

impl QueryPlanBuilder {
    pub fn new(parameters: Parameters, fragments_by_name: HashMap<String, GJFragmentDefinition>, variables_resolvers: Vec<VariablesResolver>, rss_build_context: RssBuildContext) -> Self {
        Self { parameters, fragments_by_name, variables_resolvers, rss_build_context, variable_to_resolver: variables_resolvers.todo!("translate CallExpression at Kotlin line 473").to_map(), all_fragments: HashMap::new(), retained_fragments: HashSet::new(), field_type_child_plans: LazyFieldTypeChildPlans::new(parameters, rss_build_context), built: false }
    }

    pub fn build(&self, selection_set: GJSelectionSet, parent_type: GraphQLCompositeType, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, required_selection_set_id: Option<Id>) -> QueryPlan {
        todo!("translate CallExpression at Kotlin line 509");
        self.built = true;
        let state = build_state(selection_set, State::new(QueryPlan::selection_set::empty(parent_type), Constraints::unconstrained::narrow_types(self.parameters.schema.rels.possible_object_types(parent_type)), vec![], QueryPlanIndex::builder()));
        let planned_fragments = QueryPlan::Fragments::new(self.retained_fragments.associate_with(todo!("translate CallableReferenceExpression at Kotlin line 524")), self.fragments_by_name);
        let active_variable_names = state.selection_set.active_variable_names(planned_fragments);
        let variable_definitions = selection_set.collect_variable_definitions(self.parameters.schema.schema, parent_type.as_named_element().name, self.fragments_by_name).todo!("translate CallExpression at Kotlin line 532");
        let active_variables_resolvers = self.variables_resolvers.todo!("translate CallExpression at Kotlin line 534");
        return QueryPlan::new(state.selection_set, planned_fragments, active_variables_resolvers, state.child_plan_ids, state.index_builder.build(), attribution, execution_condition, variable_definitions, required_selection_set_id);
    }

    fn build_state(&self, selection_set: GJSelectionSet, state: State) -> State {
        let result = selection_set.selections.todo!("translate CallExpression at Kotlin line 554");
        return result.copy(QueryPlan::SelectionSet::new(result.selection_set.parent_type, result.selection_set.selections, state.selection_set_enclosing_variable_references, result.conditionally_excluded_coordinates));
    }

    fn active_variable_names(&self, fragments: Fragments) -> HashSet<String> { todo!("translate CallExpression at Kotlin line 573") }

    fn build_required_selection_set_plans(&self, possible_parent_types: MaskedSet<GraphQLObjectType>, field: GJField) -> Vec<ChildPlanBuildResult> { possible_parent_types.todo!("translate CallExpression at Kotlin line 631") }

    fn build_field_type_child_plans(&self, field_type: GraphQLNamedOutputType) -> FieldTypeChildPlans {
        if todo!("translate IsExpression at Kotlin line 643") {
            return FieldTypeChildPlans::empty;
        };
        return self.field_type_child_plans;
    }

    fn build_child_plans_from_required_selection_sets(&self, required_selection_sets: Vec<RequiredSelectionSet>, origin_coordinate: Option<Coordinate>) -> Vec<ChildPlanBuildResult> { required_selection_sets.todo!("translate CallExpression at Kotlin line 653") }

    fn build_variables_plans(&self, variable_references: HashSet<String>) -> Vec<ChildPlanBuildResult> { variable_references.todo!("translate CallExpression at Kotlin line 664") }

    fn build_child_plan(&self, rss: RequiredSelectionSet, origin_coordinate: Option<Coordinate>) -> ChildPlanBuildResult { ChildPlanBuildResult::new(rss.id, self.parameters.schema.schema.get_type_as(rss.selections.type_name), build_rss_plan(rss), origin_coordinate) }

    fn variable_references(&self) -> SelectionVariableReferences { variable_references_in(arguments, directives) }

    fn variable_references(&self) -> SelectionVariableReferences { variable_references_in(directives) }

    fn variable_references(&self) -> SelectionVariableReferences { variable_references_in(directives) }

    fn variable_references(&self) -> SelectionVariableReferences { variable_references_in(directives) }

    fn variable_references_in(&self, arguments: Vec<GJArgument>, directives: Vec<GJDirective>) -> SelectionVariableReferences {
        let references = linked_set_of();
        arguments.todo!("translate CallExpression at Kotlin line 703");
        directives.todo!("translate CallExpression at Kotlin line 708");
        let variable_plan_names = references.todo!("translate CallExpression at Kotlin line 719");
        let collection_variable_references = references.todo!("translate CallExpression at Kotlin line 720");
        return SelectionVariableReferences::new(references.to_list(), variable_plan_names, collection_variable_references);
    }

    fn build_rss_plan(&self, rss: RequiredSelectionSet) -> Option<QueryPlan> { build_rss_plan(self.parameters, self.rss_build_context, rss) }

    fn is_drop(&self) -> bool { solve(Constraints::ctx::empty) == Constraints::resolution::drop }

    fn plus_conditionally_excluded_coordinates(&self, coordinates: HashSet<Coordinate>) -> State { if coordinates.is_empty() {
        self;
    } else {
        copy(conditionally_excluded_coordinates + coordinates);
    } }

    fn collect_dropped_coordinates(&self, selection_set: GJSelectionSet, type_condition_name: String, spread_fragments: HashSet<String>) -> HashSet<Coordinate> {
        let coordinates = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 742");
        let type_condition = todo!("translate CallExpression at Kotlin line 779");
        collect(selection_set, type_condition, spread_fragments);
        return coordinates;
    }

    fn fragment_definition(&self, name: String, gjdef: GJFragmentDefinition, frag_type: GraphQLCompositeType, spread_fragments: HashSet<String>) -> FragmentDefinition {
        todo!("translate SafeQualifiedExpression at Kotlin line 792");
        let fragment_variable_references = gjdef.variable_references();
        let frag_state = build_state(gjdef.selection_set, State::new(QueryPlan::selection_set::empty(frag_type), Constraints::unconstrained::narrow_types(self.parameters.schema.rels.possible_object_types(frag_type)), vec![], Index::Builder::new(), spread_fragments));
        let fragment_variables_plan_dependencies = build_variables_plans(fragment_variable_references.variable_plan_names);
        let fragment_variables_plan_ids = fragment_variables_plan_dependencies.todo!("translate CallExpression at Kotlin line 807");
        let fragment_child_plan_ids = (fragment_variables_plan_ids + frag_state.child_plan_ids).distinct();
        let fragment_definition = QueryPlan::FragmentDefinition::new(frag_state.selection_set, gjdef, fragment_child_plan_ids, fragment_variable_references.references, Index::Builder::new()::add_all(fragment_variables_plan_dependencies.todo!("translate CallExpression at Kotlin line 816"))::add(frag_state.index_builder.build())::build());
        self.all_fragments[name] = fragment_definition;
        return fragment_definition;
    }

    fn process_fragment_selection_set(&self, selection_set: GJSelectionSet, type_condition_name: String, state: State) -> State {
        let type_condition = todo!("translate CallExpression at Kotlin line 829");
        let new_constraints = state.constraints.narrow_types(self.parameters.schema.rels.possible_object_types(type_condition));
        return build_state(selection_set, state.copy(new_constraints, state.selection_set.copy(type_condition)));
    }

    fn process_field(&self, sel: GJField, state: State) -> State { todo!("translate CallExpression at Kotlin line 850") }

    fn process_inline_fragment(&self, sel: GJInlineFragment, state: State) -> State { todo!("translate CallExpression at Kotlin line 934") }

    fn process_fragment_spread(&self, sel: GJFragmentSpread, state: State) -> State { todo!("translate CallExpression at Kotlin line 993") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlanBuilder_State {
    pub selection_set: SelectionSet,
    pub constraints: Constraints,
    pub child_plan_ids: Vec<Id>,
    pub index_builder: Builder<Id, QueryPlan>,
    pub selection_set_enclosing_variable_references: Vec<SelectionVariableReference>,
    pub resolver_coordinate: Option<Coordinate>,
    pub resolved_by_coordinate: Option<Coordinate>,
    pub conditionally_excluded_coordinates: HashSet<Coordinate>,
    pub spread_fragments: HashSet<String>,
    pub parent_type: GraphQLCompositeType,
}

impl QueryPlanBuilder_State {
    pub fn new(selection_set: SelectionSet, constraints: Constraints, child_plan_ids: Vec<Id>, index_builder: Builder<Id, QueryPlan>, selection_set_enclosing_variable_references: Vec<SelectionVariableReference>, resolver_coordinate: Option<Coordinate>, resolved_by_coordinate: Option<Coordinate>, conditionally_excluded_coordinates: HashSet<Coordinate>, spread_fragments: HashSet<String>) -> Self {
        Self { selection_set, constraints, child_plan_ids, index_builder, selection_set_enclosing_variable_references, resolver_coordinate, resolved_by_coordinate, conditionally_excluded_coordinates, spread_fragments, parent_type: todo!("derive property at Kotlin line 494") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlanBuilder_ChildPlanBuildResult {
    pub id: Id,
    pub parent_type: GraphQLCompositeType,
    pub plan: Option<QueryPlan>,
    pub origin_coordinate: Option<Coordinate>,
}

impl QueryPlanBuilder_ChildPlanBuildResult {
    pub fn new(id: Id, parent_type: GraphQLCompositeType, plan: Option<QueryPlan>, origin_coordinate: Option<Coordinate>) -> Self {
        Self { id, parent_type, plan, origin_coordinate }
    }

    pub fn to_field_child_plan(&self) -> FieldChildPlan { FieldChildPlan::new(self.id, self.parent_type, todo!("translate CallExpression at Kotlin line 621")) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlanBuilder_SelectionVariableReferences {
    pub references: Vec<SelectionVariableReference>,
    pub variable_plan_names: HashSet<String>,
    pub collection_variable_references: Vec<SelectionVariableReference>,
}

impl QueryPlanBuilder_SelectionVariableReferences {
    pub fn new(references: Vec<SelectionVariableReference>, variable_plan_names: HashSet<String>, collection_variable_references: Vec<SelectionVariableReference>) -> Self {
        Self { references, variable_plan_names, collection_variable_references }
    }
}

// Kotlin line 1040
fn build_rss_plan(parameters: Parameters, rss_build_context: RssBuildContext, rss: RequiredSelectionSet) -> Option<QueryPlan> {
    let key = RssCacheKey::new(rss.id, parameters.schema.hash_code());
    todo!("translate SafeQualifiedExpression at Kotlin line 1061");
    if todo!("translate BinaryExpression at Kotlin line 1062") {
        return None;
    };
    let local_build_context = if rss_build_context.building.is_empty() {
        RssBuildContext::new(ConcurrentHashMap::new());
    } else {
        rss_build_context;
    };
    local_build_context.building.add(rss.id);
    let plan = todo!("translate TryExpression at Kotlin line 1077");
    rss_build_context.cache.put_if_absent(key, plan);
    local_build_context.cache.put_if_absent(key, plan);
    return plan;
}

// Kotlin line 1098
pub struct LazyFieldTypeChildPlans {
    parameters: Parameters,
    rss_build_context: RssBuildContext,
}

impl LazyFieldTypeChildPlans {
    pub fn new(parameters: Parameters, rss_build_context: RssBuildContext) -> Self {
        Self { parameters, rss_build_context }
    }

    pub fn plans_for(&self, object_type: GraphQLObjectType) -> Vec<QueryPlan> {
        let required_selection_sets = self.parameters.registry.get_type_checker_required_selection_sets(object_type.name);
        if required_selection_sets.is_empty() {
            return vec![];
        };
        return required_selection_sets.todo!("translate CallExpression at Kotlin line 1107");
    }
}

// Kotlin line 1113
pub struct DocumentKey {

}

impl DocumentKey {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentKey_Fragment {
    pub name: String,
}

impl DocumentKey_Fragment {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentKey_Operation {
    pub name: Option<String>,
}

impl DocumentKey_Operation {
    pub fn new(name: Option<String>) -> Self {
        Self { name }
    }
}

// Kotlin line 1130
#[derive(Debug, Clone, PartialEq)]
pub struct RssCacheKey {
    pub required_selection_set_id: Id,
    pub schema_hash_code: i32,
}

impl RssCacheKey {
    pub fn new(required_selection_set_id: Id, schema_hash_code: i32) -> Self {
        Self { required_selection_set_id, schema_hash_code }
    }
}

// Kotlin line 1136
pub struct RssBuildContext {
    pub cache: ConcurrentHashMap<RssCacheKey, QueryPlan>,
    pub building: HashSet<Id>,
}

impl RssBuildContext {
    pub fn new(cache: ConcurrentHashMap<RssCacheKey, QueryPlan>, building: HashSet<Id>) -> Self {
        Self { cache, building }
    }
}

// Kotlin line 1152
fn print_as_field_set(receiver: ParsedSelections) -> String { selections.selections.todo!("translate CallExpression at Kotlin line 1152") }

// Kotlin line 1154
fn resolve_document_key(document: Document, document_key: Option<DocumentKey>) -> DocumentKey {
    let operations = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 1162").java);
    return document_key.unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 1164")).unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 1165")).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 1166"));
}
