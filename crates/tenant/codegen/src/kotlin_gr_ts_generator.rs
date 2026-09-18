// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/KotlinGRTsGenerator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::kotlin_code_gen_args::KotlinCodeGenArgs;
use crate::kotlin_grt_files_builder::KotlinGRTFilesBuilder;
use crate::flag_file_reader_util::should_use_binary_schema;
use vd_shared_utils::timer::Timer;

// Kotlin line 21
pub struct KotlinGRTsGenerator {
    output_archive: Option<File>,
    generated_dir: File,
    schema_root: Option<File>,
    schema_files: Vec<File>,
    binary_schema_file: File,
    flag_file: File,
    pkg_for_generated_classes: String,
}

impl KotlinGRTsGenerator {
    pub fn new() -> Self {
        Self { output_archive: todo!("derive property at Kotlin line 34"), generated_dir: todo!("derive property at Kotlin line 36"), schema_root: todo!("derive property at Kotlin line 38"), schema_files: todo!("derive property at Kotlin line 39"), binary_schema_file: todo!("derive property at Kotlin line 41"), flag_file: todo!("derive property at Kotlin line 43"), pkg_for_generated_classes: todo!("derive property at Kotlin line 45") }
    }

    pub fn run(&self) {
        let use_binary_schema = should_use_binary_schema(self.flag_file);
        if self.generated_dir.exists() { self.generated_dir.delete_recursively() };
        self.generated_dir.mkdirs();
        let timer = Timer::new();
        let schema = timer.todo!("translate CallExpression at Kotlin line 55");
        let args = KotlinCodeGenArgs::new(self.pkg_for_generated_classes, self.generated_dir, timer, ViaductBaseTypeMapper::new(schema));
        let grt_builder = KotlinGRTFilesBuilder::builder_from(args);
        timer.todo!("translate CallExpression at Kotlin line 74");
        timer.todo!("translate CallExpression at Kotlin line 78");
    }
}

pub struct KotlinGRTsGenerator_Main {

}

impl KotlinGRTsGenerator_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { KotlinGRTsGenerator::new()::main(args) }
}
