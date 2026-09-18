// Draft only. Source core/shared/viaductschema/src/jmh/kotlin/viaduct/graphql/schema/LargeSchemaBenchmarkHelper.kt
use std::collections::{HashMap, HashSet};
use crate::read_files::read_types_from_ur_ls;

// Kotlin line 14
#[derive(Debug, Clone, PartialEq)]
pub struct LargeSchemaBenchmarkData {
    pub text_schema_file: File,
    pub binary_schema_file: File,
    pub schema_sdl: String,
    pub binary_schema_bytes: Vec<u8>,
}

impl LargeSchemaBenchmarkData {
    pub fn new(text_schema_file: File, binary_schema_file: File, schema_sdl: String, binary_schema_bytes: Vec<u8>) -> Self {
        Self { text_schema_file, binary_schema_file, schema_sdl, binary_schema_bytes }
    }

    pub fn cleanup(&self) {
        self.text_schema_file.delete();
        self.binary_schema_file.delete();
    }
}

// Kotlin line 29
pub struct LargeSchemaBenchmarkHelper {

}

impl LargeSchemaBenchmarkHelper {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn load_zipped_schema(&self, version: String) -> Option<GraphQLSchema> {
        return todo!("translate TryExpression at Kotlin line 40");
    }

    pub fn prepare_benchmark_data(&self, schema: GraphQLSchema, schema_name: String) -> LargeSchemaBenchmarkData {
        let schema_sdl = SchemaPrinter::new()::print(schema);
        let text_schema_file = File::create_temp_file(schema_name, ".graphqls".to_owned());
        let binary_schema_file = File::create_temp_file(schema_name, ".bschema".to_owned());
        text_schema_file.write_text(schema_sdl);
        let viaduct_schema = ViaductSchema::from_type_definition_registry(vec![text_schema_file]);
        let binary_out = ByteArrayOutputStream::new();
        viaduct_schema.to_binary_file(binary_out);
        let binary_schema_bytes = binary_out.to_byte_array();
        binary_schema_file.write_bytes(binary_schema_bytes);
        File::new(format!("/tmp/{}.graphqls", schema_name))::write_text(schema_sdl);
        File::new(format!("/tmp/{}.bschema", schema_name))::write_bytes(binary_schema_bytes);
        println!(format!("Setup complete ({}):", schema_name));
        println!(todo!("translate StringTemplateExpression at Kotlin line 103"));
        println!(todo!("translate StringTemplateExpression at Kotlin line 104"));
        println!(todo!("translate StringTemplateExpression at Kotlin line 105"));
        println!(format!("  Files written to: /tmp/{}.graphqls and /tmp/{}.bschema", schema_name, schema_name));
        return LargeSchemaBenchmarkData::new(text_schema_file, binary_schema_file, schema_sdl, binary_schema_bytes);
    }
}
