// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/BinarySchemaGenerator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct BinarySchemaGenerator {
    schema_files: Vec<File>,
    output_file: File,
}

impl BinarySchemaGenerator {
    pub fn new() -> Self {
        Self { schema_files: todo!("derive property at Kotlin line 23"), output_file: todo!("derive property at Kotlin line 25") }
    }

    pub fn run(&self) {
        todo!("translate TryExpression at Kotlin line 29");
    }

    fn print_schema_diagnostics(&self) {
        println!("BinarySchemaGenerator failed while parsing schema input.".to_owned());
        println!("Schema files in parse order:".to_owned());
        self.schema_files.todo!("translate CallExpression at Kotlin line 43");
        println!("Begin exact concatenated schema input:".to_owned());
        self.schema_files.todo!("translate CallExpression at Kotlin line 47");
        println!();
        println!("End exact concatenated schema input".to_owned());
    }
}

pub struct BinarySchemaGenerator_Main {

}

impl BinarySchemaGenerator_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { BinarySchemaGenerator::new()::main(args) }
}
