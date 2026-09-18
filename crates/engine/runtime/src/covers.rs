// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/Covers.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 11
pub fn covers(receiver: EngineSelectionSet, other: EngineSelectionSet, implicitly_covered_fields: HashSet<String>, implicitly_covered_top_level_fields: HashSet<String>) -> bool {
    if todo!("translate BinaryExpression at Kotlin line 21") { return true };
    return Covers::new(schema, implicitly_covered_fields, implicitly_covered_top_level_fields)::covers(vec![self], other);
}

// Kotlin line 29
pub struct Covers {
    schema: EngineSchema,
    implicitly_covered_fields: HashSet<String>,
    implicitly_covered_top_level_fields: HashSet<String>,
}

impl Covers {
    pub fn new(schema: EngineSchema, implicitly_covered_fields: HashSet<String>, implicitly_covered_top_level_fields: HashSet<String>) -> Self {
        Self { schema, implicitly_covered_fields, implicitly_covered_top_level_fields }
    }

    pub fn covers(&self, covered: Vec<EngineSelectionSet>, required: EngineSelectionSet, top_level: bool) -> bool {
        let required_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 39").unwrap_or_else(|| return true);
        todo!("translate ForExpression at Kotlin line 41");
        return true;
    }

    fn is_implicitly_covered(&self, required_selection: EngineSelection, field_type: KotlinAny, top_level: bool) -> bool { todo!("translate IsExpression at Kotlin line 77") && (todo!("translate BinaryExpression at Kotlin line 79") || (top_level && todo!("translate BinaryExpression at Kotlin line 80"))) }

    fn matching_covered_children(&self, covered: Vec<EngineSelectionSet>, type_: GraphQLObjectType, required_projection: EngineSelectionSet, required_selection: EngineSelection) -> Vec<EngineSelectionSet> {
        let children = vec![];
        todo!("translate CallExpression at Kotlin line 90");
        return children;
    }

    fn has_matching_covered_field(&self, covered: Vec<EngineSelectionSet>, type_: GraphQLObjectType, required_projection: EngineSelectionSet, required_selection: EngineSelection) -> bool {
        todo!("translate CallExpression at Kotlin line 110");
        return false;
    }

    fn for_each_matching_covered_selection(&self, covered_selection_sets: Vec<EngineSelectionSet>, type_: GraphQLObjectType, required_projection: EngineSelectionSet, required_selection: EngineSelection, visit: Box<dyn Fn(EngineSelectionSet, EngineSelection) -> ()>) {
        let required_arguments = required_projection.arguments_of_selection(type_.name, required_selection.selection_name).unwrap_or_else(|| HashMap::new());
        todo!("translate ForExpression at Kotlin line 128");
    }

    fn selection_set_for_type_or_null(&self, type_: GraphQLObjectType) -> Option<EngineSelectionSet> {
        let selection_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 146").unwrap_or_else(|| return None);
        if todo!("translate BinaryExpression at Kotlin line 147") { return None };
        return selection_set_for_type(type_.name);
    }

    fn matches(&self, other: EngineSelection) -> bool { field_name == other.field_name && selection_name == other.selection_name }

    fn selection_applies(&self, condition_name: String, type_: GraphQLObjectType) -> bool {
        if condition_name == type_.name { return true };
        let condition = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 158").unwrap_or_else(|| return false);
        return todo!("translate BinaryExpression at Kotlin line 159");
    }
}
