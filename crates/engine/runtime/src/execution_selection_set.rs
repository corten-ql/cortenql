// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecutionSelectionSet.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::field_directives::FieldDirectives;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::fragment::Fragment;
use vd_engine_api::fragment::FragmentSource;
use vd_engine_api::fragment_variables::FragmentVariables;
use vd_engine_api::coordinate::gj;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::resolver_selection_projector::ResolverOwnedSelectionProjectable;
use crate::constraints::Constraints;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelation;
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 39
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionSelectionSet {
    ctx: Ctx,
    projection_type: GraphQLCompositeType,
    source: SelectionSet,
    requests_base_type: bool,
    pub schema: EngineSchema,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub type_: String,
    projection: ProjectedSelectionSet,
    field_selections: Vec<FieldSelection>,
}

impl ExecutionSelectionSet {
    pub fn new(ctx: Ctx, projection_type: GraphQLCompositeType, source: SelectionSet, requests_base_type: bool) -> Self {
        Self { ctx, projection_type, source, requests_base_type, schema: todo!("derive property at Kotlin line 74"), variables: todo!("derive property at Kotlin line 75"), type_: todo!("derive property at Kotlin line 76"), projection: todo!("derive property at Kotlin line 78"), field_selections: todo!("derive property at Kotlin line 81") }
    }

    pub fn selections(&self) -> Vec<EngineSelection> { self.field_selections.todo!("translate CallExpression at Kotlin line 85") }

    pub fn conditionally_excluded_result_keys(&self) -> HashSet<String> { self.projection.excluded_result_keys_by_type.todo!("translate CallExpression at Kotlin line 89").keys }

    pub fn traversable_selections(&self) -> Vec<EngineSelection> { self.field_selections.todo!("translate CallExpression at Kotlin line 93") }

    pub fn to_selection_set(&self) -> GJSelectionSet { to_selection_set(false) }

    fn to_selection_set(&self, retain_empty_composite_fields: bool) -> GJSelectionSet {
        let selections = self.field_selections.todo!("translate CallExpression at Kotlin line 102").todo!("translate CallExpression at Kotlin line 103");
        return GJSelectionSet::new(selections);
    }

    pub fn project_owned_selections(&self, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> EngineSelectionSet {
        let query_plan = todo!("translate CallExpression at Kotlin line 119");
        let projection_object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122");
        let projected_plan = query_plan.project_resolver_owned_selections(self.schema, self.ctx.query_plan_filter_ctx, self.source, projection_object_type, dispatcher_registry, resolver_type);
        return copy(self.ctx.copy(projected_plan.fragments, projected_plan), projected_plan.selection_set);
    }

    pub fn add_variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet {
        self.variables.todo!("translate CallExpression at Kotlin line 141");
        return copy(self.ctx.copy(self.variables + variables));
    }

    pub fn to_fragment(&self) -> Fragment { Fragment::new(FragmentSource::create(to_document()), FragmentVariables::from_map(self.variables)) }

    pub fn to_nodelike_selection_set(&self, node_field_name: String, arguments: Vec<Argument>) -> EngineSelectionSet {
        let is_node = self.type_ == "Node".to_owned();
        let implements_node = todo!("translate SafeQualifiedExpression at Kotlin line 160") == true;
        todo!("translate CallExpression at Kotlin line 161");
        let query_type = self.schema.schema.query_type;
        if is_empty() {
            return copy(query_type, QueryPlan::selection_set::empty(query_type), false);
        };
        let node_field = GJField::new_field(node_field_name)::arguments(arguments)::selection_set(to_selection_set())::build();
        let node_selection = QueryPlan::Field::new(node_field_name, Constraints::unconstrained, node_field, to_query_plan_selection_set(), vec![], FieldTypeChildPlans::empty);
        return copy(query_type, QueryPlan::SelectionSet::new(query_type, node_selection), true);
    }

    fn to_query_plan_selection_set(&self) -> SelectionSet { QueryPlan::SelectionSet::new(self.projection_type, self.field_selections.todo!("translate CallExpression at Kotlin line 197").todo!("translate CallExpression at Kotlin line 198"), self.projection.excluded_result_keys_by_type.todo!("translate CallExpression at Kotlin line 209")) }

    pub fn print_as_field_set(&self) -> String { to_selection_set().selections.todo!("translate CallExpression at Kotlin line 215") }

    pub fn contains_field(&self, type_: String, field: String) -> bool { todo!("translate CallExpression at Kotlin line 222") != None }

    pub fn contains_selection(&self, type_: String, selection_name: String) -> bool { todo!("translate CallExpression at Kotlin line 227") != None }

    pub fn resolve_selection(&self, type_: String, selection_name: String) -> EngineSelection {
        let selection = todo!("translate CallExpression at Kotlin line 233");
        return todo!("translate CallExpression at Kotlin line 234");
    }

    pub fn requests_type(&self, type_: String) -> bool {
        let requested_type = composite_type(type_);
        return self.projection.requested_types.todo!("translate CallExpression at Kotlin line 241");
    }

    pub fn selection_set_for_field(&self, type_: String, field: String) -> EngineSelectionSet {
        let selection_type = composite_type(type_);
        let subselection_type = field_definition(type_, field).composite_output_type(type_, field);
        return todo!("translate CallExpression at Kotlin line 256");
    }

    pub fn selection_set_for_selection(&self, type_: String, selection_name: String) -> EngineSelectionSet {
        let selection_type = fields_container(type_);
        let field_name = resolve_selection(type_, selection_name).field_name;
        let subselection_type = field_definition(type_, field_name).composite_output_type(type_, field_name);
        return todo!("translate CallExpression at Kotlin line 266");
    }

    pub fn selection_set_for_type(&self, type_: String) -> EngineSelectionSet {
        let next_type = composite_type(type_);
        if next_type == self.projection_type { return self };
        todo!("translate CallExpression at Kotlin line 272");
        return copy(next_type);
    }

    pub fn is_empty(&self) -> bool { self.field_selections.is_empty() }

    pub fn is_transitively_empty(&self) -> bool {
        if is_empty() { return true };
        return self.field_selections.todo!("translate CallExpression at Kotlin line 283").todo!("translate CallExpression at Kotlin line 284");
    }

    pub fn arguments_of_selection(&self, type_: String, selection_name: String) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("translate SafeQualifiedExpression at Kotlin line 296") }

    pub fn field_directives_of_selection(&self, type_: String, selection_name: String) -> Option<FieldDirectives> { todo!("translate SafeQualifiedExpression at Kotlin line 312") }

    fn collect_selection_set(&self, selection_set: SelectionSet, current_type: GraphQLCompositeType, spread_fragments: HashSet<String>, requests_current_type: bool, inherited_constraints: Constraints, possible_object_types: MaskedSet<GraphQLObjectType>) -> ProjectedSelectionSet {
        let fields = vec![];
        let requested_types = HashSet::new();
        let excluded = HashMap::new();
        todo!("translate ForExpression at Kotlin line 326");
        if requests_current_type { requested_types += current_type };
        todo!("translate NamedFunction at Kotlin line 333");
        todo!("translate ForExpression at Kotlin line 341");
        return ProjectedSelectionSet::new(fields, requested_types, excluded);
    }

    fn collect_dropped(&self, current_type: GraphQLCompositeType, selection: Selection, excluded: HashMap<String, HashSet<GraphQLCompositeType>>, possible_object_types: MaskedSet<GraphQLObjectType>) {
        todo!("translate WhenExpression at Kotlin line 396");
    }

    fn narrow_to(&self, type_: GraphQLCompositeType) -> MaskedSet<GraphQLObjectType> { intersect(self.schema.rels.possible_object_types(type_)) }

    fn subselections(&self, selection_type: GraphQLCompositeType, subselection_type: GraphQLCompositeType, match_: Box<dyn Fn(FieldSelection) -> bool>) -> EngineSelectionSet {
        todo!("translate CallExpression at Kotlin line 422");
        let child_selections = self.field_selections.todo!("translate CallExpression at Kotlin line 426");
        let child_selection_sets = child_selections.todo!("translate CallExpression at Kotlin line 427");
        let child_selection_set = QueryPlan::SelectionSet::new(subselection_type, child_selection_sets.todo!("translate CallExpression at Kotlin line 430"), child_selection_sets.todo!("translate CallExpression at Kotlin line 431").distinct(), child_selection_sets.todo!("translate CallExpression at Kotlin line 432"));
        return copy(subselection_type, child_selection_set, child_selections.is_not_empty());
    }

    fn find_selection(&self, type_: String, match_: Box<dyn Fn(FieldSelection) -> bool>) -> Option<FieldSelection> {
        let requested_type = composite_type(type_);
        return self.field_selections.todo!("translate CallExpression at Kotlin line 448");
    }

    fn is_selectable_on(&self, type_: GraphQLCompositeType) -> bool {
        let relation = self.schema.rels.relation_unwrapped(type_condition, type_);
        return (relation == GraphQLTypeRelation::same || relation == GraphQLTypeRelation::wider_than) && !constraints.solve(self.ctx.constraints_ctx_for(type_)).is_drop;
    }

    fn is_spreadable_to(&self, type_: GraphQLCompositeType) -> bool { self.schema.rels.is_spreadable(type_condition, type_) && !constraints.solve(self.ctx.constraints_ctx_for(type_)).is_drop }

    fn is_dropped_by_directives(&self) -> bool { constraints.clear_types().solve(self.ctx.constraints_ctx_without_types).is_drop }

    fn composite_type(&self, name: String) -> GraphQLCompositeType {
        let type_ = todo!("translate CallExpression at Kotlin line 464");
        return todo!("translate CallExpression at Kotlin line 467");
    }

    fn fields_container(&self, name: String) -> GraphQLFieldsContainer { todo!("translate CallExpression at Kotlin line 473") }

    fn field_definition(&self, selection: FieldSelection) -> GraphQLFieldDefinition { field_definition(selection.type_condition.name, selection.field_name) }

    fn field_definition(&self, type_: String, field: String) -> GraphQLFieldDefinition { todo!("translate CallExpression at Kotlin line 483") }

    fn composite_output_type(&self, type_: String, field: String) -> GraphQLCompositeType { todo!("translate CallExpression at Kotlin line 491") }

    fn to_document(&self, fragment_name: String) -> Document { if is_empty() {
        Document::new(vec![]);
    } else {
        Document::new(vec![FragmentDefinition::new_fragment_definition()::name(fragment_name)::type_condition(TypeName::new(self.type_))::selection_set(to_selection_set())::build()]);
    } }

    fn to_ast_field(&self, retain_empty_composite_fields: bool) -> Option<GJField> {
        let child_selection_set = selection_set.unwrap_or_else(|| return field);
        let child_type = field_definition(self).composite_output_type(type_condition.name, field_name);
        let child_ast = copy(child_type, child_selection_set, true).to_selection_set(retain_empty_composite_fields);
        if child_ast.selections.is_empty() && !retain_empty_composite_fields { return None };
        return field.todo!("translate CallExpression at Kotlin line 519");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionSelectionSet_Ctx {
    pub schema: EngineSchema,
    pub fragments: Fragments,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_context: GraphQLContext,
    pub locale: Locale,
    pub query_plan: Option<QueryPlan>,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    pub collect_fields: CollectFields,
    pub coerced_variables: CoercedVariables,
    pub constraints_ctx_without_types: Ctx,
    pub query_plan_filter_ctx: QueryPlanFilterCtx,
}

impl ExecutionSelectionSet_Ctx {
    pub fn new(schema: EngineSchema, fragments: Fragments, variables: HashMap<String, Option<KotlinAny>>, graph_ql_context: GraphQLContext, locale: Locale, query_plan: Option<QueryPlan>, field_rss_origin_filtering_kill_switch_enabled: bool, collect_fields: CollectFields) -> Self {
        Self { schema, fragments, variables, graph_ql_context, locale, query_plan, field_rss_origin_filtering_kill_switch_enabled, collect_fields, coerced_variables: CoercedVariables::of(variables), constraints_ctx_without_types: Constraints::Ctx::new(self.coerced_variables, None), query_plan_filter_ctx: todo!("derive property at Kotlin line 61") }
    }

    pub fn constraints_ctx_for(&self, type_: GraphQLCompositeType) -> Ctx { Constraints::Ctx::new(self.coerced_variables, self.schema.rels.possible_object_types(type_)) }
}

pub struct ExecutionSelectionSet_Companion {

}

impl ExecutionSelectionSet_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, schema: EngineSchema, query_plan: QueryPlan, variables: HashMap<String, Option<KotlinAny>>, graph_ql_context: GraphQLContext, locale: Locale) -> EngineSelectionSet {
        let parent_type = todo!("translate CallExpression at Kotlin line 530");
        return create(schema, parent_type.name, query_plan.selection_set, query_plan.fragments, variables, graph_ql_context, locale, query_plan);
    }

    pub fn create(&self, schema: EngineSchema, field_type: GraphQLOutputType, selection_set: Option<SelectionSet>, fragments: Fragments, variables: HashMap<String, Option<KotlinAny>>, graph_ql_context: GraphQLContext, locale: Locale, query_plan: Option<QueryPlan>, field_rss_origin_filtering_kill_switch_enabled: bool, collect_fields: CollectFields) -> Option<EngineSelectionSet> {
        let composite_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 557").unwrap_or_else(|| return None);
        return create(schema, composite_type.name, selection_set.unwrap_or_else(|| QueryPlan::selection_set::empty(composite_type)), fragments, variables, graph_ql_context, locale, query_plan, field_rss_origin_filtering_kill_switch_enabled, collect_fields);
    }

    pub fn create(&self, schema: EngineSchema, type_name: String, selection_set: SelectionSet, fragments: Fragments, variables: HashMap<String, Option<KotlinAny>>, graph_ql_context: GraphQLContext, locale: Locale, query_plan: Option<QueryPlan>, field_rss_origin_filtering_kill_switch_enabled: bool, collect_fields: CollectFields) -> EngineSelectionSet {
        let projection_type = schema.schema.get_type_as(type_name);
        todo!("translate CallExpression at Kotlin line 586");
        return ExecutionSelectionSet::new(Ctx::new(schema, fragments, variables, graph_ql_context, locale, query_plan, field_rss_origin_filtering_kill_switch_enabled, collect_fields), projection_type, selection_set, true);
    }
}

pub trait ExecutionSelectionSet_Companion_FieldSelection {
    fn type_condition(&self) -> GraphQLCompositeType;
    fn selection(&self) -> Selection;
    fn constraints(&self) -> Constraints;
    fn field_name(&self) -> String;
    fn result_key(&self) -> String;
    fn selection_set(&self) -> Option<SelectionSet>;
    fn arguments(&self) -> Vec<Argument>;
    fn directives(&self) -> Vec<Directive>;
    fn field(&self) -> GJField;
    fn to_engine_selection(&self) -> EngineSelection { EngineSelection::new(self.type_condition.name, self.field_name, self.result_key) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionSelectionSet_Companion_QueryPlanFieldSelection {
    pub type_condition: GraphQLCompositeType,
    query_plan_field: Field,
    pub constraints: Constraints,
    pub selection: Selection,
    pub field_name: String,
    pub result_key: String,
    pub selection_set: Option<SelectionSet>,
    pub arguments: Vec<Argument>,
    pub directives: Vec<Directive>,
    pub field: GJField,
}

impl ExecutionSelectionSet_Companion_QueryPlanFieldSelection {
    pub fn new(type_condition: GraphQLCompositeType, query_plan_field: Field, constraints: Constraints) -> Self {
        Self { type_condition, query_plan_field, constraints, selection: todo!("derive property at Kotlin line 631"), field_name: todo!("derive property at Kotlin line 632"), result_key: todo!("derive property at Kotlin line 633"), selection_set: todo!("derive property at Kotlin line 634"), arguments: todo!("derive property at Kotlin line 635"), directives: todo!("derive property at Kotlin line 636"), field: todo!("derive property at Kotlin line 637") }
    }
}

pub struct ExecutionSelectionSet_Companion_FieldDirectivesImpl {
    directives: Vec<Directive>,
    ctx: Ctx,
}

impl ExecutionSelectionSet_Companion_FieldDirectivesImpl {
    pub fn new(directives: Vec<Directive>, ctx: Ctx) -> Self {
        Self { directives, ctx }
    }

    pub fn has_directive(&self, name: String, args: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> bool {
        let matching = self.directives.todo!("translate CallExpression at Kotlin line 648");
        if matching.is_empty() { return false };
        if args == None { return true };
        let directive_definition = self.ctx.schema.schema.get_directive(name).unwrap_or_else(|| return false);
        return matching.todo!("translate CallExpression at Kotlin line 653");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionSelectionSet_Companion_ProjectedSelectionSet {
    pub fields: Vec<FieldSelection>,
    pub requested_types: HashSet<GraphQLCompositeType>,
    pub excluded_result_keys_by_type: HashMap<String, HashSet<GraphQLCompositeType>>,
}

impl ExecutionSelectionSet_Companion_ProjectedSelectionSet {
    pub fn new(fields: Vec<FieldSelection>, requested_types: HashSet<GraphQLCompositeType>, excluded_result_keys_by_type: HashMap<String, HashSet<GraphQLCompositeType>>) -> Self {
        Self { fields, requested_types, excluded_result_keys_by_type }
    }
}
