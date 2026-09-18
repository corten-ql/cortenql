// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/EngineSelectionSetImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::field_directives::FieldDirectives;
use vd_engine_api::fragment::Fragment;
use vd_engine_api::fragment::FragmentSource;
use vd_engine_api::fragment_variables::FragmentVariables;
use vd_engine_api::coordinate::gj;
use crate::constraints::Constraints;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelation;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 35
#[derive(Debug, Clone, PartialEq)]
pub struct EngineSelectionSetContext {
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub fragment_definitions: HashMap<String, FragmentDefinition>,
    pub schema: EngineSchema,
    pub gj_context: GraphQLContext,
    pub locale: Locale,
    pub coerced_variables: CoercedVariables,
    pub constraints_ctx: Ctx,
}

impl EngineSelectionSetContext {
    pub fn new(variables: HashMap<String, Option<KotlinAny>>, fragment_definitions: HashMap<String, FragmentDefinition>, schema: EngineSchema, gj_context: GraphQLContext, locale: Locale) -> Self {
        Self { variables, fragment_definitions, schema, gj_context, locale, coerced_variables: CoercedVariables::of(variables), constraints_ctx: Constraints::Ctx::new(self.coerced_variables, None) }
    }
}

// Kotlin line 46
#[derive(Debug, Clone, PartialEq)]
pub struct FieldSelection {
    pub field: Field,
    pub type_condition: GraphQLCompositeType,
    pub constraints: Constraints,
}

impl FieldSelection {
    pub fn new(field: Field, type_condition: GraphQLCompositeType, constraints: Constraints) -> Self {
        Self { field, type_condition, constraints }
    }

    pub fn to_string(&self) -> String { todo!("translate CallExpression at Kotlin line 53") }
}

// Kotlin line 63
pub struct TypedFieldSelection {
    pub selection: FieldSelection,
    source: EngineSelectionSetImpl,
    pub field_name: String,
    pub has_subselections: bool,
}

impl TypedFieldSelection {
    pub fn new(selection: FieldSelection, source: EngineSelectionSetImpl) -> Self {
        Self { selection, source, field_name: todo!("derive property at Kotlin line 70"), has_subselections: todo!("derive property at Kotlin line 73") }
    }

    pub fn output_type(&self, parent_type: GraphQLObjectType) -> GraphQLCompositeType { self.source.output_type(self.selection, parent_type) }

    pub fn child_selection_set(&self, output_type: GraphQLCompositeType) -> EngineSelectionSetImpl { self.source.child_selection_set(self.selection, output_type) }
}

// Kotlin line 81
pub trait EngineSelectionSetImpl {
    fn def(&self) -> GraphQLCompositeType;
    fn selections(&self) -> Vec<FieldSelection>;
    fn requested_types(&self) -> HashSet<GraphQLCompositeType>;
    fn constraints(&self) -> Constraints;
    fn ctx(&self) -> EngineSelectionSetContext;
    fn conditionally_excluded_result_keys_by_type(&self) -> HashMap<String, HashSet<GraphQLCompositeType>> { HashMap::new() }
    fn type_(&self) -> String { self.def.name }
    fn schema(&self) -> EngineSchema { self.ctx.schema }
    fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 135") { return true };
        let other_impl = todo!("translate WhenExpression at Kotlin line 137");
        return self.def == other_impl.def && self.selections == other_impl.selections && self.requested_types == other_impl.requested_types && self.constraints == other_impl.constraints && self.ctx == other_impl.ctx;
    }
    fn hash_code(&self) -> i32 {
        let mut result = self.def.hash_code();
        result = 31 * result + self.selections.hash_code();
        result = 31 * result + self.requested_types.hash_code();
        result = 31 * result + self.constraints.hash_code();
        result = 31 * result + self.ctx.hash_code();
        return result;
    }
    fn selections(&self) -> Vec<EngineSelection> { self.selections.todo!("translate CallExpression at Kotlin line 159") }
    fn conditionally_excluded_result_keys(&self) -> HashSet<String> { self.conditionally_excluded_result_keys_by_type.keys }
    fn traversable_selections(&self) -> Vec<EngineSelection> {
        let type_ = composite_type(type_);
        return self.selections.todo!("translate CallExpression at Kotlin line 165");
    }
    fn to_selection_set(&self) -> SelectionSet {
        let new_selections = self.selections.group_by(todo!("translate LambdaExpression at Kotlin line 184"), todo!("translate LambdaExpression at Kotlin line 184")).todo!("translate CallExpression at Kotlin line 185").todo!("translate CallExpression at Kotlin line 187");
        return SelectionSet::new(new_selections);
    }
    fn add_variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet {
        self.ctx.variables.todo!("translate CallExpression at Kotlin line 193");
        let new_ctx = self.ctx.copy(self.ctx.variables + variables);
        todo!("translate DestructuringDeclaration at Kotlin line 199");
        let new_dropped = new_dropped_selections.group_by(todo!("translate LambdaExpression at Kotlin line 203"), todo!("translate LambdaExpression at Kotlin line 203")).todo!("translate CallExpression at Kotlin line 204");
        return self.copy(new_ctx, new_selections, self.constraints, merge_excluded(self.conditionally_excluded_result_keys_by_type, new_dropped));
    }
    fn to_fragment(&self) -> Fragment {
        return Fragment::new(FragmentSource::create(to_document()), FragmentVariables::from_map(self.ctx.variables));
    }
    fn to_nodelike_selection_set(&self, node_field_name: String, arguments: Vec<Argument>) -> EngineSelectionSet {
        let is_node = self.type_ == "Node".to_owned();
        let implements_node = todo!("translate SafeQualifiedExpression at Kotlin line 228") == true;
        todo!("translate CallExpression at Kotlin line 229");
        let selections = to_selection_set().todo!("translate CallExpression at Kotlin line 234");
        return self.copy(self.ctx.schema.schema.query_type, selections, Constraints::unconstrained);
    }
    fn contains_field(&self, type_: String, field: String) -> bool { todo!("translate CallExpression at Kotlin line 254") != None }
    fn contains_selection(&self, type_: String, selection_name: String) -> bool { todo!("translate CallExpression at Kotlin line 259") != None }
    fn find_selection(&self, type_: String, match_: Box<dyn Fn(Field) -> bool>) -> Option<FieldSelection> {
        let u = composite_type(type_);
        return self.selections.todo!("translate CallExpression at Kotlin line 266");
    }
    fn resolve_selection(&self, type_: String, selection_name: String) -> EngineSelection { todo!("translate SafeQualifiedExpression at Kotlin line 276").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 278")) }
    fn plus(&self, selection_set: GJSelectionSet) -> EngineSelectionSetImpl { with_typed_selections(self.def, selection_set) }
    fn typed_selections(&self) -> Vec<TypedFieldSelection> { self.selections.todo!("translate CallExpression at Kotlin line 289") }
    fn with_projected_selections(&self, projected_selections: Vec<FieldSelection>) -> EngineSelectionSetImpl { copy(projected_selections, todo!("translate CallExpression at Kotlin line 294")) }
    fn child_selection_set(&self, selection: FieldSelection, output_type: GraphQLCompositeType) -> EngineSelectionSetImpl {
        let field_selection_set = todo!("translate CallExpression at Kotlin line 304");
        let base = EngineSelectionSetImpl::new(output_type, vec![], HashSet::new(), Constraints::unconstrained::narrow_to_impls(output_type, self.ctx.schema), self.ctx);
        return base + field_selection_set;
    }
    fn output_type(&self, selection: FieldSelection, parent_type: GraphQLObjectType) -> GraphQLCompositeType { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 321").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 322")) }
    fn with_typed_selections(&self, type_: GraphQLCompositeType, selection_set: GJSelectionSet, parent_constraints: Constraints, spread_fragments: HashSet<String>) -> EngineSelectionSetImpl {
        let new_selections = vec![];
        let new_requested_types = HashSet::new();
        let new_excluded = HashMap::new();
        todo!("translate NamedFunction at Kotlin line 335");
        todo!("translate NamedFunction at Kotlin line 348");
        todo!("translate NamedFunction at Kotlin line 385");
        collect(type_, selection_set, parent_constraints, spread_fragments);
        return copy(self.selections + new_selections, self.requested_types + new_requested_types, merge_excluded(self.conditionally_excluded_result_keys_by_type, new_excluded));
    }
    fn requests_type(&self, type_: String) -> bool {
        let u = composite_type(type_);
        let found = self.requested_types.todo!("translate CallExpression at Kotlin line 430");
        return found != None;
    }
    fn selection_set_for_field(&self, type_: String, field: String) -> EngineSelectionSetImpl {
        let coord = (todo!("translate BinaryExpression at Kotlin line 441")).gj;
        let subselection_type = todo!("translate SafeQualifiedExpression at Kotlin line 443").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 447"));
        return todo!("translate CallExpression at Kotlin line 449");
    }
    fn selection_set_for_selection(&self, type_: String, selection_name: String) -> EngineSelectionSetImpl {
        let selection_type = fields_container(type_);
        let subselection_type = resolve_selection(type_, selection_name).todo!("translate CallExpression at Kotlin line 458");
        return todo!("translate CallExpression at Kotlin line 468");
    }
    fn build_subselections(&self, selection_type: GraphQLCompositeType, subselection_type: GraphQLCompositeType, match_: Box<dyn Fn(Field) -> bool>) -> EngineSelectionSetImpl {
        if !self.ctx.schema.rels.is_spreadable(self.def, selection_type) {
            todo!("map exception to Result at Kotlin line 477");
        };
        let new_selections = self.selections.todo!("translate CallExpression at Kotlin line 482").todo!("translate CallExpression at Kotlin line 486");
        let base = EngineSelectionSetImpl::new(subselection_type, vec![], HashSet::new(), Constraints::unconstrained::narrow_to_impls(subselection_type, self.ctx.schema), self.ctx);
        return new_selections.todo!("translate CallExpression at Kotlin line 495");
    }
    fn selection_set_for_type(&self, type_: String) -> EngineSelectionSet {
        let u = composite_type(type_);
        if u == self.def { return self };
        if !self.ctx.schema.rels.is_spreadable(self.def, u) {
            todo!("map exception to Result at Kotlin line 504");
        };
        let new_constraints = self.constraints.narrow_types(self.ctx.schema.rels.possible_object_types(u));
        let filtered_selections = self.selections.todo!("translate CallExpression at Kotlin line 508");
        let filtered_requested_types = self.requested_types.todo!("translate CallExpression at Kotlin line 509").to_set();
        let filtered_excluded = self.conditionally_excluded_result_keys_by_type.todo!("translate CallExpression at Kotlin line 511");
        if todo!("translate IsExpression at Kotlin line 513") {
            let source_impl = copy(u, filtered_selections, filtered_requested_types, new_constraints, filtered_excluded);
            return ProjectedEngineSelectionSet::from(u, filtered_selections, self.ctx, source_impl);
        };
        return copy(u, filtered_selections, filtered_requested_types, new_constraints, filtered_excluded);
    }
    fn descend(&self, sel: Selection<KotlinAny>) -> Constraints { todo!("translate WhenExpression at Kotlin line 543") }
    fn is_dropped_by_directives(&self, sel: Selection<KotlinAny>) -> bool {
        let directives = todo!("translate WhenExpression at Kotlin line 568");
        return with_directives(directives).clear_types().solve(self.ctx.constraints_ctx).is_drop;
    }
    fn is_empty(&self) -> bool { self.selections.is_empty() }
    fn is_transitively_empty(&self) -> bool {
        if is_empty() { return true };
        return self.selections.todo!("translate CallExpression at Kotlin line 583").todo!("translate CallExpression at Kotlin line 584");
    }
    fn print_as_field_set(&self) -> String { to_selection_set().selections.todo!("translate CallExpression at Kotlin line 601") }
    fn arguments_of_selection(&self, type_: String, selection_name: String) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("translate SafeQualifiedExpression at Kotlin line 609") }
    fn field_directives_of_selection(&self, type_: String, selection_name: String) -> Option<FieldDirectives> { todo!("translate SafeQualifiedExpression at Kotlin line 625") }
    fn composite_type(&self, name: String) -> GraphQLCompositeType { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 629").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 630")) }
    fn fields_container(&self, name: String) -> GraphQLFieldsContainer { todo!("translate CallExpression at Kotlin line 633") }
    fn is_selectable_on(&self, type_: GraphQLCompositeType) -> bool {
        let rel = self.ctx.schema.rels.relation_unwrapped(type_condition, type_);
        return (rel == GraphQLTypeRelation::same || rel == GraphQLTypeRelation::wider_than) && !self.constraints.solve(constraints_ctx_for(type_)).is_drop;
    }
    fn is_spreadable_to(&self, type_: GraphQLCompositeType) -> bool { self.ctx.schema.rels.is_spreadable(type_condition, type_) && !self.constraints.solve(constraints_ctx_for(type_)).is_drop }
    fn constraints_ctx_for(&self, type_: GraphQLCompositeType) -> Ctx { self.ctx.constraints_ctx.copy(self.ctx.schema.rels.possible_object_types(type_)) }
    fn field_definition(&self, sel: FieldSelection) -> GraphQLFieldDefinition { field_definition(sel.type_condition.name, sel.field.name) }
    fn field_definition(&self, type_: String, field: String) -> GraphQLFieldDefinition { self.ctx.schema.schema.get_field_definition((todo!("translate BinaryExpression at Kotlin line 654")).gj) }
    fn as_eagerly_inlined(&self, selection: Selection<KotlinAny>, constraints: Constraints) -> Option<Selection<KotlinAny>> {
        let directives = todo!("translate WhenExpression at Kotlin line 665");
        let child = constraints.with_directives(directives).clear_types();
        if child.solve(self.ctx.constraints_ctx).is_drop { return None };
        return todo!("translate WhenExpression at Kotlin line 674");
    }
    fn as_eagerly_inlined(&self, ss: GJSelectionSet, constraints: Constraints) -> Option<GJSelectionSet> { todo!("translate SafeQualifiedExpression at Kotlin line 708") }
    fn inline_fragment_type(&self, sel: InlineFragment, enclosing: GraphQLCompositeType) -> GraphQLCompositeType { if sel.type_condition == None { enclosing } else { composite_type(sel.type_condition.name) } }
    fn get_fragment_definition(&self, name: String) -> FragmentDefinition { todo!("translate CallExpression at Kotlin line 718") }
    fn to_engine_selection(&self) -> EngineSelection { EngineSelection::new(type_condition.name, field.name, field.result_key) }
}

pub struct EngineSelectionSetImpl_Companion {
    empty_graph_ql_context: Inferred,
}

impl EngineSelectionSetImpl_Companion {
    pub fn new() -> Self {
        Self { empty_graph_ql_context: GraphQLContext::get_default() }
    }

    pub fn merge_excluded(&self, existing: HashMap<String, HashSet<GraphQLCompositeType>>, incoming: HashMap<String, HashSet<GraphQLCompositeType>>) -> HashMap<String, HashSet<GraphQLCompositeType>> {
        if existing.is_empty() { return incoming };
        if incoming.is_empty() { return existing };
        let merged = LinkedHashMap::new(existing);
        todo!("translate ForExpression at Kotlin line 743");
        return merged;
    }

    pub fn create(&self, parsed_selections: ParsedSelections, variables: HashMap<String, Option<KotlinAny>>, schema: EngineSchema, graph_ql_context: GraphQLContext) -> EngineSelectionSetImpl {
        let type_name = parsed_selections.type_name;
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 757").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 758"));
        let base = EngineSelectionSetImpl::new(type_, HashSet::new(), vec![], Constraints::unconstrained::narrow_to_impls(type_, schema), EngineSelectionSetContext::new(variables, parsed_selections.fragment_map, schema, graph_ql_context, Locale::get_default()));
        return base.with_typed_selections(type_, parsed_selections.selections);
    }
}
