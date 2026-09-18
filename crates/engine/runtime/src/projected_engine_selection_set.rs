// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/ProjectedEngineSelectionSet.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::field_directives::FieldDirectives;
use vd_engine_api::fragment::Fragment;
use vd_engine_api::coordinate::gj;

// Kotlin line 15
pub struct ProjectedEngineSelectionSet {
    concrete_type: GraphQLObjectType,
    projected_selections: Vec<FieldSelection>,
    selections_by_result_key: HashMap<String, FieldSelection>,
    field_names: HashSet<String>,
    ctx: EngineSelectionSetContext,
    pub source_impl: EngineSelectionSetImpl,
    pub type_: String,
    pub schema: Inferred,
}

impl ProjectedEngineSelectionSet {
    pub fn new(concrete_type: GraphQLObjectType, projected_selections: Vec<FieldSelection>, selections_by_result_key: HashMap<String, FieldSelection>, field_names: HashSet<String>, ctx: EngineSelectionSetContext, source_impl: EngineSelectionSetImpl) -> Self {
        Self { concrete_type, projected_selections, selections_by_result_key, field_names, ctx, source_impl, type_: todo!("derive property at Kotlin line 41"), schema: todo!("derive property at Kotlin line 42") }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 45") { return true };
        return todo!("translate WhenExpression at Kotlin line 51");
    }

    pub fn hash_code(&self) -> i32 { self.source_impl.hash_code() }

    pub fn contains_field(&self, type_: String, field: String) -> bool {
        if type_ == self.concrete_type.name { return self.field_names.contains(field) };
        return self.source_impl.contains_field(type_, field);
    }

    pub fn contains_selection(&self, type_: String, selection_name: String) -> bool {
        if type_ == self.concrete_type.name { return self.selections_by_result_key.contains_key(selection_name) };
        return self.source_impl.contains_selection(type_, selection_name);
    }

    pub fn resolve_selection(&self, type_: String, selection_name: String) -> EngineSelection {
        if type_ == self.concrete_type.name {
            return todo!("translate SafeQualifiedExpression at Kotlin line 81").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 82"));
        };
        return self.source_impl.resolve_selection(type_, selection_name);
    }

    pub fn selections(&self) -> Vec<EngineSelection> { self.projected_selections.todo!("translate CallExpression at Kotlin line 87") }

    pub fn conditionally_excluded_result_keys(&self) -> HashSet<String> { self.source_impl.conditionally_excluded_result_keys() }

    pub fn traversable_selections(&self) -> Vec<EngineSelection> { self.projected_selections.todo!("translate CallExpression at Kotlin line 92") }

    pub fn is_empty(&self) -> bool { self.projected_selections.is_empty() }

    pub fn is_transitively_empty(&self) -> bool {
        if is_empty() { return true };
        return self.projected_selections.todo!("translate CallExpression at Kotlin line 109").todo!("translate CallExpression at Kotlin line 110");
    }

    pub fn selection_set_for_type(&self, type_: String) -> EngineSelectionSet {
        let raw_type = self.ctx.schema.schema.get_type(type_).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 134"));
        let u = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 135").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 136"));
        if u == self.concrete_type { return self };
        return self.source_impl.selection_set_for_type(type_);
    }

    pub fn to_selection_set(&self) -> Inferred { self.source_impl.to_selection_set() }

    pub fn add_variables(&self, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet {
        let updated_source_impl = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 146");
        return from(self.concrete_type, updated_source_impl.selections, updated_source_impl.ctx, updated_source_impl);
    }

    pub fn to_fragment(&self) -> Fragment { self.source_impl.to_fragment() }

    pub fn to_nodelike_selection_set(&self, node_field_name: String, arguments: Vec<Argument>) -> EngineSelectionSet { self.source_impl.to_nodelike_selection_set(node_field_name, arguments) }

    pub fn print_as_field_set(&self) -> String { self.source_impl.print_as_field_set() }

    pub fn requests_type(&self, type_: String) -> bool { self.source_impl.requests_type(type_) }

    pub fn selection_set_for_field(&self, type_: String, field: String) -> EngineSelectionSet { self.source_impl.selection_set_for_field(type_, field) }

    pub fn selection_set_for_selection(&self, type_: String, selection_name: String) -> EngineSelectionSet { self.source_impl.selection_set_for_selection(type_, selection_name) }

    pub fn arguments_of_selection(&self, type_: String, selection_name: String) -> Option<HashMap<String, Option<KotlinAny>>> { self.source_impl.arguments_of_selection(type_, selection_name) }

    pub fn field_directives_of_selection(&self, type_: String, selection_name: String) -> Option<FieldDirectives> {
        if type_ == self.concrete_type.name {
            return todo!("translate SafeQualifiedExpression at Kotlin line 186");
        };
        return self.source_impl.field_directives_of_selection(type_, selection_name);
    }

    fn field_def(&self, sel: FieldSelection) -> GraphQLFieldDefinition {
        let coord = (todo!("translate BinaryExpression at Kotlin line 192")).gj;
        return self.ctx.schema.schema.get_field_definition(coord);
    }

    fn to_engine_selection(&self) -> EngineSelection { EngineSelection::new(type_condition.name, field.name, field.result_key) }
}

pub struct ProjectedEngineSelectionSet_Companion {

}

impl ProjectedEngineSelectionSet_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from(&self, concrete_type: GraphQLObjectType, filtered_selections: Vec<FieldSelection>, ctx: EngineSelectionSetContext, source_impl: EngineSelectionSetImpl) -> ProjectedEngineSelectionSet {
        let selections_by_result_key = LinkedHashMap::new(filtered_selections.len());
        todo!("translate ForExpression at Kotlin line 230");
        let field_names = filtered_selections.todo!("translate CallExpression at Kotlin line 234");
        return ProjectedEngineSelectionSet::new(concrete_type, filtered_selections, selections_by_result_key, field_names, ctx, source_impl);
    }
}
