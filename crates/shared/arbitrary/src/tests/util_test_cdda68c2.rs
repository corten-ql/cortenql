// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/UtilTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::config::ConfigKey;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::config::WeightValidator;
use vd_shared_graphql::graph_ql_oss_extensions::all_children_of_type;

// Kotlin line 26
pub struct UtilTest {

}

impl UtilTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn builtin_directives_includes_graphql_java_defaults(&self) {
        let schema = "type Query { value: String }".to_owned().as_schema;
        let missing = schema.directives.todo!("translate CallExpression at Kotlin line 30").to_set() - builtin_directives.keys;
        assert!(missing.is_empty(), format!("Missing builtin directives: {}", missing));
    }

    pub fn print_as_sdl_fragment_preserves_custom_directives_and_omits_builtins(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent().as_schema;
        let fragment = SchemaParser::new()::parse(schema.print_as_sdl_fragment());
        assert_eq!(set_of("custom".to_owned()), fragment.get_directive_definitions().keys);
    }

    pub fn graph_ql_types_can_be_roundtripped_through_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 49").trim_indent();
        let doc = sdl.as_document;
        let schema = sdl.as_schema;
        let types = doc.all_children_of_type();
        assert!(types.is_not_empty());
        types.todo!("translate CallExpression at Kotlin line 72");
    }

    pub fn document_comparator_and_execution_input_comparator_sorts_documents_by_node_count(&self) {
        let q1 = "{ someVeryLongFieldName }".to_owned();
        let q2 = "{ x { y } }".to_owned();
        todo!("translate CallExpression at Kotlin line 84");
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn string_as_schema(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        assert_not_null(schema.query_type.get_field("x".to_owned()));
    }

    pub fn string_as_document(&self) {
        let sdl = "type Query {x: Int}".to_owned();
        assert_eq!(sdl, AstPrinter::print_ast_compact(sdl.as_document));
    }

    pub fn maybe_throw_resolver_exception(&self) { todo!("translate CallExpression at Kotlin line 112") }

    pub fn viaduct_schema_objects(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 129").as_viaduct_schema;
        let obj_names = schema.objects.todo!("translate CallExpression at Kotlin line 136").to_set();
        assert!(obj_names.contains_all(set_of("Obj".to_owned(), "Query".to_owned())));
        assert!(obj_names.intersect(set_of("Union".to_owned(), "I".to_owned(), "Int".to_owned(), "__Type".to_owned())).is_empty());
    }

    pub fn viaduct_schema_object_coordinates(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 143").as_viaduct_schema;
        let coords = schema.object_coordinates;
        assert!(coords.contains_all(set_of(todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 155"))));
        assert!(coords.intersect(set_of(todo!("translate BinaryExpression at Kotlin line 163"), todo!("translate BinaryExpression at Kotlin line 164"), todo!("translate BinaryExpression at Kotlin line 165"))).is_empty());
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 172")), schema.object_coordinates(schema.schema.get_type_as("I".to_owned())).to_set());
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 179")), schema.object_coordinates(schema.schema.get_type_as("Union".to_owned())).to_set());
    }
}

// Kotlin line 186
fn assert_types_equal(t1: Type<KotlinAny>, t2: Type<KotlinAny>) {
    todo!("translate WhenExpression at Kotlin line 190");
}
