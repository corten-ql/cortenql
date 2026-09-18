// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchemaEdgeCaseTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::utils_062e958d::BUILTIN_SCALARS;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::utils_062e958d::create_schema_with_source_locations;

// Kotlin line 21
pub struct ToGraphQLSchemaEdgeCaseTest {

}

impl ToGraphQLSchemaEdgeCaseTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn same_type_referenced_multiple_times_uses_cached_instance(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 36").trim_indent();
        let schema = parse_and_convert(sdl);
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 44");
        let company_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 45");
        let home_address = user_type.get_field_definition("home".to_owned()).type_;
        let work_address = user_type.get_field_definition("work".to_owned()).type_;
        let hq_address = company_type.get_field_definition("hq".to_owned()).type_;
        todo!("translate BinaryExpression at Kotlin line 52");
        todo!("translate BinaryExpression at Kotlin line 53");
    }

    pub fn additional_scalars_adds_scalars_not_in_schema(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 60");
        let tdr = SchemaParser::new()::parse(sdl);
        let original_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let viaduct_schema = ViaductSchema::from_graph_ql_schema(original_schema);
        let converted_schema = viaduct_schema.to_graph_ql_schema(HashSet::new(), set_of("CustomScalar1".to_owned(), "CustomScalar2".to_owned()));
        converted_schema.get_type("CustomScalar1".to_owned()).should_not_be_null();
        converted_schema.get_type("CustomScalar2".to_owned()).should_not_be_null();
    }

    pub fn object_type_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 79")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema();
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 84");
    }

    pub fn enum_type_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 91"), todo!("translate BinaryExpression at Kotlin line 92")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema();
        let enum_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 97");
        todo!("translate BinaryExpression at Kotlin line 98");
    }

    pub fn input_type_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 105"), todo!("translate BinaryExpression at Kotlin line 106")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema();
        let input_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 111");
        todo!("translate BinaryExpression at Kotlin line 112");
    }

    pub fn interface_type_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 119"), todo!("translate BinaryExpression at Kotlin line 120")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema();
        let interface_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 125");
        todo!("translate BinaryExpression at Kotlin line 126");
    }

    pub fn union_type_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 133"), todo!("translate BinaryExpression at Kotlin line 134"), todo!("translate BinaryExpression at Kotlin line 135"), todo!("translate BinaryExpression at Kotlin line 136")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema();
        let union_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 141");
        todo!("translate BinaryExpression at Kotlin line 142");
    }

    pub fn custom_scalar_preserves_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 149"), todo!("translate BinaryExpression at Kotlin line 150")], BUILTIN_SCALARS);
        let converted = schema.to_graph_ql_schema(set_of("DateTime".to_owned()));
        let scalar_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 155");
        todo!("translate BinaryExpression at Kotlin line 156");
    }

    pub fn deeply_nested_self_referential_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 163").trim_indent();
        verify_round_trip(sdl);
    }

    pub fn recursive_input_types_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 177").trim_indent();
        verify_round_trip(sdl);
    }
}

pub struct ToGraphQLSchemaEdgeCaseTest_Companion {

}

impl ToGraphQLSchemaEdgeCaseTest_Companion {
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
