// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchemaRoundTripTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::schema_diff::SchemaDiff;

// Kotlin line 11
pub struct ToGraphQLSchemaRoundTripTest {

}

impl ToGraphQLSchemaRoundTripTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn realistic_user_management_schema(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent();
        round_trip(sdl, set_of("ID".to_owned(), "Int".to_owned()));
    }

    pub fn schema_with_all_type_kinds(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 75").trim_indent();
        round_trip(sdl, set_of("ID".to_owned(), "DateTime".to_owned()));
    }
}

pub struct ToGraphQLSchemaRoundTripTest_Companion {

}

impl ToGraphQLSchemaRoundTripTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn round_trip(&self, sdl: String, scalars_needed: HashSet<String>) {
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
}
