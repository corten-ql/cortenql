// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/EngineSelectionSetExtensionsOSS.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::coordinate::gj;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelation;

// Kotlin line 17
pub fn hash(receiver: EngineSelectionSet) -> String { self.print_as_field_set().sha256_hash() }

// Kotlin line 20
pub fn to_document(receiver: EngineSelectionSet, fragment_name: String) -> Document { if is_empty() {
    Document::new(vec![]);
} else {
    Document::new(vec![to_fragment_definition(fragment_name)]);
} }

// Kotlin line 31
pub fn to_fragment_definition(receiver: EngineSelectionSet, fragment_name: String) -> FragmentDefinition { FragmentDefinition::new_fragment_definition()::name(fragment_name)::type_condition(TypeName::new(type_))::selection_set(to_selection_set())::build() }

// Kotlin line 42
pub fn all_coords(receiver: EngineSelectionSet, schema: EngineSchema) -> HashSet<Coordinate> { todo!("translate CallExpression at Kotlin line 47") }

// Kotlin line 66
pub fn reachable_objects(receiver: EngineSelectionSet, schema: EngineSchema) -> HashSet<String> { todo!("translate CallExpression at Kotlin line 71") }

// Kotlin line 91
pub fn coord() -> Coordinate { todo!("property initialization at Kotlin line 91") }

// Kotlin line 94
pub fn coordinates() -> HashSet<Coordinate> { todo!("property initialization at Kotlin line 94") }

// Kotlin line 104
pub fn relation(receiver: EngineSelectionSet, schema: EngineSchema, selection: EngineSelection) -> Relation {
    let ss_type = schema.schema.get_type_as(type_);
    let selection_type = schema.schema.get_type_as(selection.type_condition);
    return schema.rels.relation(ss_type, selection_type);
}

// Kotlin line 117
fn concrete_object_type_names(type_name: String, scope_type: GraphQLCompositeType, schema: EngineSchema) -> Vec<String> {
    let type_ = schema.schema.get_type_as(type_name);
    return schema.rels.possible_object_types(type_).intersect(schema.rels.possible_object_types(scope_type)).todo!("translate CallExpression at Kotlin line 125");
}

// Kotlin line 128
fn concrete_object_type_names(type_name: String, schema: EngineSchema) -> Vec<String> {
    let type_ = schema.schema.get_type_as(type_name);
    return schema.rels.possible_object_types(type_).todo!("translate CallExpression at Kotlin line 133");
}
