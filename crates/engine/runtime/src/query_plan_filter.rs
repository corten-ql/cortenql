// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/QueryPlanFilter.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::constraints::Constraints;
use crate::key_tree::KeyTree;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_utils::identity_keys::IdentityTriple;

// Kotlin line 23
pub fn filter_to(receiver: QueryPlan, shape: KeyTree, context: QueryPlanFilterCtx, source: Option<SelectionSet>, projection_type: Option<GraphQLObjectType>) -> QueryPlan {
    let effective_source = source.unwrap_or_else(|| selection_set);
    let filtered = QueryPlanFilter::new(self, shape, context)::filter(effective_source, projection_type);
    let new_variables_resolvers = variables_resolvers.todo!("translate CallExpression at Kotlin line 49");
    let new_child_plan_ids = new_variables_resolvers.todo!("translate CallExpression at Kotlin line 51").distinct();
    return copy(filtered.selection_set, QueryPlan::fragments::empty, new_variables_resolvers, new_child_plan_ids, variable_definitions.todo!("translate CallExpression at Kotlin line 59"));
}

// Kotlin line 63
#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlanFilterCtx {
    pub schema: EngineSchema,
    pub variables: CoercedVariables,
    pub graph_ql_context: GraphQLContext,
    pub locale: Locale,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    pub collect_fields: CollectFields,
    pub incremental_execution_enabled: bool,
}

impl QueryPlanFilterCtx {
    pub fn new(schema: EngineSchema, variables: CoercedVariables, graph_ql_context: GraphQLContext, locale: Locale, field_rss_origin_filtering_kill_switch_enabled: bool, collect_fields: CollectFields, incremental_execution_enabled: bool) -> Self {
        Self { schema, variables, graph_ql_context, locale, field_rss_origin_filtering_kill_switch_enabled, collect_fields, incremental_execution_enabled }
    }
}

// Kotlin line 84
pub struct QueryPlanFilter {
    source_plan: QueryPlan,
    shape: KeyTree,
    context: QueryPlanFilterCtx,
    project_selection_set: Inferred,
}

impl QueryPlanFilter {
    pub fn new(source_plan: QueryPlan, shape: KeyTree, context: QueryPlanFilterCtx) -> Self {
        Self { source_plan, shape, context, project_selection_set: todo!("translate CallableReferenceExpression at Kotlin line 91").memoize(HashMap::new(16), todo!("translate CallableReferenceExpression at Kotlin line 91")) }
    }

    pub fn filter(&self, source: SelectionSet, projection_type: Option<GraphQLObjectType>) -> FilteredQueryPlan {
        let filtered = project_selection_set(source, self.shape, projection_type);
        let active_variable_names = filtered.selection_set.retained_variable_names();
        return FilteredQueryPlan::new(filtered.selection_set, active_variable_names);
    }

    fn project_selection_set_uncached(&self, source: SelectionSet, shape: KeyTree, projection_type: Option<GraphQLObjectType>) -> FilteredSelectionSet {
        let selections = vec![];
        let fields_by_type = shape.keys_by_type();
        let concrete_source_type = projection_type.unwrap_or_else(|| (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 115")));
        if concrete_source_type != None {
            todo!("translate CallExpression at Kotlin line 117");
            let fields = fields_by_type[concrete_source_type];
            if fields != None {
                let branch = project_for_type(source, concrete_source_type, fields);
                selections += branch.selection_set.selections;
            };
        } else {
            todo!("translate ForExpression at Kotlin line 126");
        };
        return FilteredSelectionSet::new(QueryPlan::SelectionSet::new(concrete_source_type.unwrap_or_else(|| source.parent_type), selections, source.enclosing_variable_references, source.conditionally_excluded_coordinates));
    }

    fn project_for_type(&self, selection_set: SelectionSet, concrete_type: GraphQLObjectType, fields: HashMap<Key, KeyTree>) -> FilteredSelectionSet {
        let collected = self.context.collect_fields(self.context.schema, selection_set, self.context.variables, concrete_type, self.source_plan.fragments, self.context.field_rss_origin_filtering_kill_switch_enabled, self.context.incremental_execution_enabled, None).collected_fields_map;
        let selections = vec![];
        todo!("translate ForExpression at Kotlin line 166");
        if selections.is_empty() {
            selections += empty_composite_selection_set(concrete_type).selections;
        };
        return FilteredSelectionSet::new(QueryPlan::SelectionSet::new(concrete_type, selections, selection_set.enclosing_variable_references, selection_set.conditionally_excluded_coordinates));
    }

    fn project_field_occurrences(&self, field: CollectedField, concrete_type: GraphQLObjectType, child_shape: KeyTree, child_type: Option<GraphQLCompositeType>) -> FilteredSelectionSet {
        let selections = vec![];
        todo!("translate ForExpression at Kotlin line 213");
        return FilteredSelectionSet::new(QueryPlan::SelectionSet::new(concrete_type, selections));
    }

    fn empty_composite_selection_set(&self, type_: GraphQLCompositeType) -> SelectionSet {
        let field = GJField::new_field("__typename".to_owned())::build();
        return QueryPlan::SelectionSet::new(type_, vec![QueryPlan::Field::new("__typename".to_owned(), Constraints::unconstrained, field, None, vec![], FieldTypeChildPlans::empty)]);
    }
}

// Kotlin line 261
pub fn retained_variable_names(receiver: SelectionSet) -> HashSet<String> {
    let visited = IdentityHashMap::new();
    let names = HashSet::new();
    todo!("translate NamedFunction at Kotlin line 266");
    visit(self);
    return names;
}

// Kotlin line 288
#[derive(Debug, Clone, PartialEq)]
pub struct FilteredQueryPlan {
    pub selection_set: SelectionSet,
    pub active_variable_names: HashSet<String>,
}

impl FilteredQueryPlan {
    pub fn new(selection_set: SelectionSet, active_variable_names: HashSet<String>) -> Self {
        Self { selection_set, active_variable_names }
    }
}

// Kotlin line 293
pub struct FilteredSelectionSet {
    pub selection_set: SelectionSet,
}

impl FilteredSelectionSet {
    pub fn new(selection_set: SelectionSet) -> Self {
        Self { selection_set }
    }
}
