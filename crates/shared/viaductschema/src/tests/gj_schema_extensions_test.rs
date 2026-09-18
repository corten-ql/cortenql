// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 11
pub struct GJSchemaExtensionsTest {
    sdl: String,
}

impl GJSchemaExtensionsTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 13").trim_indent() }
    }

    pub fn getters_return_underlying_graphql_java_definitions(&self) {
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(read_types(self.sdl));
        let schema = ViaductSchema::from_graph_ql_schema(graph_ql_schema);
        assert_same(graph_ql_schema.get_type("Date".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 30")).gj_def);
        assert_same(graph_ql_schema.get_type("Role".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 31")).gj_def);
        assert_same(graph_ql_schema.get_type("SearchResult".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 32")).gj_def);
        assert_same(graph_ql_schema.get_type("Node".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 33")).gj_def);
        assert_same(graph_ql_schema.get_type("User".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 34")).gj_def);
        assert_same(graph_ql_schema.get_type("Filter".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 35")).gj_def);
        assert_same(graph_ql_schema.get_directive("tag".to_owned()), schema.directives.get_value("tag".to_owned()).gj_def);
        let def: Def = schema.types.get_value("User".to_owned());
        assert_same(graph_ql_schema.get_type("User".to_owned()), def.gj_def);
    }

    pub fn getters_reject_definitions_from_other_schema_representations(&self) {
        let raw = ViaductSchema::from_type_definition_registry(read_types(self.sdl));
        let filtered = ViaductSchema::from_graph_ql_schema(read_types(self.sdl))::filter(NoopSchemaFilter::new());
        todo!("translate CallExpression at Kotlin line 47");
        todo!("translate CallExpression at Kotlin line 50");
    }
}
