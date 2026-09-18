// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchemaDirectiveTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::schema_diff::SchemaDiff;

// Kotlin line 14
pub struct ToGraphQLSchemaDirectiveTest {

}

impl ToGraphQLSchemaDirectiveTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn multiple_directives_with_various_argument_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 23").trim_indent();
        verify_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn directives_on_interface_and_implementing_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent();
        verify_round_trip(sdl, set_of("ID".to_owned()));
    }

    pub fn repeatable_directive_applied_multiple_times(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 64").trim_indent();
        verify_round_trip(sdl);
        let schema = parse_and_convert(sdl);
        let foo_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 71");
        let tag_directives = foo_type.applied_directives.todo!("translate CallExpression at Kotlin line 72");
        todo!("translate BinaryExpression at Kotlin line 73");
    }

    pub fn applied_directive_with_input_object_argument_on_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent();
        verify_round_trip(sdl);
    }

    pub fn deprecated_field_with_reason_preserved(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 88").trim_indent();
        verify_round_trip(sdl);
        let schema = parse_and_convert(sdl);
        let field = schema.query_type.get_field_definition("foo".to_owned());
        todo!("translate BinaryExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 95");
    }
}

pub struct ToGraphQLSchemaDirectiveTest_Companion {

}

impl ToGraphQLSchemaDirectiveTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn verify_round_trip(&self, sdl: String, scalars_needed: HashSet<String>) {
        let tdr = SchemaParser::new()::parse(sdl);
        let expected_graph_ql_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let expected_viaduct_schema = ViaductSchema::from_graph_ql_schema(expected_graph_ql_schema);
        let actual_graph_ql_schema = expected_viaduct_schema.to_graph_ql_schema(scalars_needed);
        let actual_viaduct_schema = ViaductSchema::from_graph_ql_schema(actual_graph_ql_schema);
        let schema_diff_result = SchemaDiff::new(expected_viaduct_schema, actual_viaduct_schema)::diff();
        schema_diff_result.assert_empty();
        let extra_diff_result = GraphQLSchemaExtraDiff::new(expected_graph_ql_schema, actual_graph_ql_schema)::diff();
        extra_diff_result.assert_empty();
    }

    fn parse_and_convert(&self, sdl: String, scalars_needed: HashSet<String>) -> GraphQLSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        let original_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let viaduct_schema = ViaductSchema::from_graph_ql_schema(original_schema);
        return viaduct_schema.to_graph_ql_schema(scalars_needed);
    }
}
