// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/QueryPlan.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::VariablesResolver;
use crate::dispatcher_registry::DispatcherRegistry;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::constraints::Constraints;

// Kotlin line 32
#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan {
    pub selection_set: SelectionSet,
    pub fragments: Fragments,
    pub variables_resolvers: Vec<VariablesResolver>,
    pub child_plan_ids: Vec<Id>,
    base_index: QueryPlanIndex,
    pub attribution: Option<ExecutionAttribution>,
    pub execution_condition: QueryPlanExecutionCondition,
    pub variable_definitions: Vec<VariableDefinition>,
    pub required_selection_set_id: Option<Id>,
    pub parent_type: GraphQLCompositeType,
    pub contains_defer_directive: bool,
    pub index: QueryPlanIndex,
}

impl QueryPlan {
    pub fn new(selection_set: SelectionSet, fragments: Fragments, variables_resolvers: Vec<VariablesResolver>, child_plan_ids: Vec<Id>, base_index: QueryPlanIndex, attribution: Option<ExecutionAttribution>, execution_condition: QueryPlanExecutionCondition, variable_definitions: Vec<VariableDefinition>, required_selection_set_id: Option<Id>) -> Self {
        Self { selection_set, fragments, variables_resolvers, child_plan_ids, base_index, attribution, execution_condition, variable_definitions, required_selection_set_id, parent_type: todo!("derive property at Kotlin line 58"), contains_defer_directive: todo!("derive property at Kotlin line 61"), index: if required_selection_set_id == None {
        base_index;
    } else {
        Index::Builder::new()::add(base_index)::add(required_selection_set_id, self)::build();
    } }
    }

    fn contains_defer_directive(&self) -> bool { selections.todo!("translate CallExpression at Kotlin line 68") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_Parameters {
    pub query: String,
    pub schema: EngineSchema,
    pub registry: RequiredSelectionSetRegistry,
    pub dispatcher_registry: DispatcherRegistry,
    pub execution_condition: QueryPlanExecutionCondition,
}

impl QueryPlan_Parameters {
    pub fn new(query: String, schema: EngineSchema, registry: RequiredSelectionSetRegistry, dispatcher_registry: DispatcherRegistry, execution_condition: QueryPlanExecutionCondition) -> Self {
        Self { query, schema, registry, dispatcher_registry, execution_condition }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_SelectionVariableReference {
    pub name: String,
    pub kind: Kind,
}

impl QueryPlan_SelectionVariableReference {
    pub fn new(name: String, kind: Kind) -> Self {
        Self { name, kind }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryPlan_SelectionVariableReference_Kind {
    FIELD_ARGUMENT,
    CONDITIONAL_DIRECTIVE,
    DIRECTIVE
}

pub trait QueryPlan_Selection {
    fn constraints(&self) -> Constraints;
    fn variable_references(&self) -> Vec<SelectionVariableReference> { vec![] }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_Field {
    pub result_key: String,
    pub constraints: Constraints,
    pub field: GJField,
    pub selection_set: Option<SelectionSet>,
    pub child_plans: Vec<FieldChildPlan>,
    pub field_type_child_plans: FieldTypeChildPlans,
    pub metadata: Option<FieldMetadata>,
    pub variable_references: Vec<SelectionVariableReference>,
}

impl QueryPlan_Field {
    pub fn new(result_key: String, constraints: Constraints, field: GJField, selection_set: Option<SelectionSet>, child_plans: Vec<FieldChildPlan>, field_type_child_plans: FieldTypeChildPlans, metadata: Option<FieldMetadata>, variable_references: Vec<SelectionVariableReference>) -> Self {
        Self { result_key, constraints, field, selection_set, child_plans, field_type_child_plans, metadata, variable_references }
    }

    pub fn to_string(&self) -> String { AstPrinter::print_ast(self.field) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_FragmentSpread {
    pub name: String,
    pub constraints: Constraints,
    pub variable_references: Vec<SelectionVariableReference>,
    pub fragment_spread: Option<GJFragmentSpread>,
}

impl QueryPlan_FragmentSpread {
    pub fn new(name: String, constraints: Constraints, variable_references: Vec<SelectionVariableReference>, fragment_spread: Option<GJFragmentSpread>) -> Self {
        Self { name, constraints, variable_references, fragment_spread }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_InlineFragment {
    pub selection_set: SelectionSet,
    pub constraints: Constraints,
    pub variable_references: Vec<SelectionVariableReference>,
    pub inline_fragment: Option<GJInlineFragment>,
}

impl QueryPlan_InlineFragment {
    pub fn new(selection_set: SelectionSet, constraints: Constraints, variable_references: Vec<SelectionVariableReference>, inline_fragment: Option<GJInlineFragment>) -> Self {
        Self { selection_set, constraints, variable_references, inline_fragment }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_FragmentDefinition {
    pub selection_set: SelectionSet,
    pub gj_def: GJFragmentDefinition,
    pub child_plan_ids: Vec<Id>,
    pub variable_references: Vec<SelectionVariableReference>,
    pub index: QueryPlanIndex,
}

impl QueryPlan_FragmentDefinition {
    pub fn new(selection_set: SelectionSet, gj_def: GJFragmentDefinition, child_plan_ids: Vec<Id>, variable_references: Vec<SelectionVariableReference>, index: QueryPlanIndex) -> Self {
        Self { selection_set, gj_def, child_plan_ids, variable_references, index }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_Fragments {
    pub map: HashMap<String, FragmentDefinition>,
    pub source: HashMap<String, GJFragmentDefinition>,
}

impl QueryPlan_Fragments {
    pub fn new(map: HashMap<String, FragmentDefinition>, source: HashMap<String, GJFragmentDefinition>) -> Self {
        Self { map, source }
    }

    pub fn plus(&self, other: Fragments) -> Fragments { copy(self.map + other.map, self.source + other.source) }

    pub fn plus(&self, entry: (String, FragmentDefinition)) -> Fragments { copy(self.map + entry, self.source + (todo!("translate BinaryExpression at Kotlin line 207"))) }
}

pub struct QueryPlan_Fragments_Companion {
    pub empty: Fragments,
}

impl QueryPlan_Fragments_Companion {
    pub fn new() -> Self {
        Self { empty: Fragments::new(HashMap::new()) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_SelectionSet {
    pub parent_type: GraphQLCompositeType,
    pub selections: Vec<Selection>,
    pub enclosing_variable_references: Vec<SelectionVariableReference>,
    pub conditionally_excluded_coordinates: HashSet<Coordinate>,
}

impl QueryPlan_SelectionSet {
    pub fn new(parent_type: GraphQLCompositeType, selections: Vec<Selection>, enclosing_variable_references: Vec<SelectionVariableReference>, conditionally_excluded_coordinates: HashSet<Coordinate>) -> Self {
        Self { parent_type, selections, enclosing_variable_references, conditionally_excluded_coordinates }
    }

    pub fn plus(&self, selection: Selection) -> SelectionSet { copy(self.selections + selection) }
}

pub struct QueryPlan_SelectionSet_Companion {

}

impl QueryPlan_SelectionSet_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self, parent_type: GraphQLCompositeType) -> SelectionSet { SelectionSet::new(parent_type, vec![]) }

    pub fn merge(&self, selection_sets: Vec<SelectionSet>, schema: GraphQLSchema) -> SelectionSet {
        let first = selection_sets.first();
        if selection_sets.len() == 1 { return first };
        let parent_type = selection_sets.todo!("translate CallExpression at Kotlin line 260");
        return SelectionSet::new(parent_type, selection_sets.todo!("translate CallExpression at Kotlin line 266"), selection_sets.todo!("translate CallExpression at Kotlin line 267"), selection_sets.todo!("translate CallExpression at Kotlin line 268"));
    }

    fn merged_parent_type(&self, a: GraphQLCompositeType, b: GraphQLCompositeType, schema: GraphQLSchema) -> GraphQLCompositeType {
        if a == b { return a };
        if todo!("translate IsExpression at Kotlin line 278") && schema.is_possible_type(a, b) { return b };
        if todo!("translate IsExpression at Kotlin line 279") && schema.is_possible_type(b, a) { return a };
        todo!("map exception to Result at Kotlin line 280");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan_FieldMetadata {
    pub resolved_by_coordinate: Option<Coordinate>,
}

impl QueryPlan_FieldMetadata {
    pub fn new(resolved_by_coordinate: Option<Coordinate>) -> Self {
        Self { resolved_by_coordinate }
    }
}

pub struct QueryPlan_FieldMetadata_Companion {
    pub empty: FieldMetadata,
}

impl QueryPlan_FieldMetadata_Companion {
    pub fn new() -> Self {
        Self { empty: FieldMetadata::new(None) }
    }
}

// Kotlin line 305
pub fn defer_directive() -> Option<Directive> { todo!("property initialization at Kotlin line 305") }

// Kotlin line 313
pub fn defer_directive() -> Option<Directive> { todo!("property initialization at Kotlin line 313") }

// Kotlin line 317
pub fn to_ast_selection_set(receiver: SelectionSet, enclosing_type_name: String) -> GJSelectionSet { to_ast_selection_set(enclosing_type_name, IdentityHashMap::new()) }

// Kotlin line 330
fn to_ast_selection_set(receiver: SelectionSet, enclosing_type_name: String, memo: IdentityHashMap<SelectionSet, GJSelectionSet>) -> GJSelectionSet {
    let rendered = memo.todo!("translate CallExpression at Kotlin line 335");
    if enclosing_type_name == parent_type.name { return rendered };
    return GJSelectionSet::new_selection_set()::selection(GJInlineFragment::new_inline_fragment()::type_condition(GJTypeName::new(parent_type.name))::selection_set(rendered)::build())::build();
}

// Kotlin line 350
fn to_ast_selections(receiver: Selection, parent_type: GraphQLCompositeType, memo: IdentityHashMap<SelectionSet, GJSelectionSet>) -> Vec<GJSelection<KotlinAny>> { todo!("translate WhenExpression at Kotlin line 354") }

// Kotlin line 373
fn field_type_name(receiver: GraphQLCompositeType, field_name: String) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 374") }

// Kotlin line 378
pub fn with_selection_set(receiver: MergedField, selection_set: GJSelectionSet) -> MergedField { MergedField::new_merged_field(fields.todo!("translate CallExpression at Kotlin line 379"))::add_deferred_executions(deferred_executions)::build() }

// Kotlin line 383
fn with_selection_set(receiver: GJField, selection_set: Option<GJSelectionSet>) -> GJField { if todo!("translate BinaryExpression at Kotlin line 384") {
    self;
} else {
    todo!("translate CallExpression at Kotlin line 387");
} }

// Kotlin line 390
pub trait FieldTypeChildPlans {
    fn plans_for(&self, object_type: GraphQLObjectType) -> Vec<QueryPlan>;
}

pub struct FieldTypeChildPlans_Companion {
    pub empty: FieldTypeChildPlans,
}

impl FieldTypeChildPlans_Companion {
    pub fn new() -> Self {
        Self { empty: todo!("translate ObjectLiteralExpression at Kotlin line 401") }
    }

    pub fn invoke(&self, plans_for: Box<dyn Fn(GraphQLObjectType) -> Vec<QueryPlan>>) -> FieldTypeChildPlans { todo!("translate ObjectLiteralExpression at Kotlin line 406") }
}
