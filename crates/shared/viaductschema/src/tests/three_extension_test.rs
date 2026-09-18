// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ThreeExtensionTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct ThreeExtensionTest {

}

impl ThreeExtensionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn enum_three_extensions_with_members_and_directives(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent();
        todo!("translate CallExpression at Kotlin line 30");
    }

    pub fn object_three_extensions_with_fields_and_directives(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 53").trim_indent();
        todo!("translate CallExpression at Kotlin line 63");
    }

    pub fn interface_three_extensions_with_fields_and_directives(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 86").trim_indent();
        todo!("translate CallExpression at Kotlin line 102");
    }

    pub fn input_three_extensions_with_fields_and_directives(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent();
        todo!("translate CallExpression at Kotlin line 135");
    }

    pub fn union_three_extensions_with_members_and_directives(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 158").trim_indent();
        todo!("translate CallExpression at Kotlin line 172");
    }

    fn verify_three_extensions<T>(&self, sdl: String, type_name: String, verifier: Box<dyn Fn(T) -> ()>) {
        let registry = SchemaParser::new()::parse(sdl);
        println!(format!("=== GJSchemaRaw: {} ===", type_name));
        let gj_schema_raw = ViaductSchema::from_type_definition_registry(registry);
        let raw_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 203");
        verifier(raw_type);
        println!(format!("=== GJSchema: {} ===", type_name));
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = ViaductSchema::from_graph_ql_schema(graph_ql_schema);
        let built_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 210");
        verifier(built_type);
    }
}
