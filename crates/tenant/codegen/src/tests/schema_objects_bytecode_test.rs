// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/SchemaObjectsBytecodeTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::code_gen_args::CodeGenArgs;
use crate::grt_class_files_builder_base::GRTClassFilesBuilderBase;

// Kotlin line 26
pub struct SchemaObjectsBytecodeTest {
    temp_dir: File,
    schema_file: File,
    binary_schema_file: File,
    flag_file: File,
    generated_dir: File,
    output_archive: File,
    pkg_file: File,
    mock_grt_builder: GRTClassFilesBuilderBase,
}

impl SchemaObjectsBytecodeTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 27"), schema_file: todo!("derive property at Kotlin line 29"), binary_schema_file: todo!("derive property at Kotlin line 30"), flag_file: todo!("derive property at Kotlin line 31"), generated_dir: todo!("derive property at Kotlin line 32"), output_archive: todo!("derive property at Kotlin line 33"), pkg_file: todo!("derive property at Kotlin line 34"), mock_grt_builder: todo!("derive property at Kotlin line 35") }
    }

    pub fn setup(&self) {
        let sdl = "type Query { hello: String }".to_owned();
        self.binary_schema_file = File::new(self.temp_dir, "schema.bgql".to_owned())::todo!("translate CallExpression at Kotlin line 40");
        self.schema_file = File::new(self.temp_dir, "schema.gql".to_owned())::todo!("translate CallExpression at Kotlin line 43");
        self.flag_file = File::new(self.temp_dir, "viaduct_build_flags.bzl".to_owned())::todo!("translate CallExpression at Kotlin line 47");
        self.schema_file.write_text(sdl);
        self.flag_file.write_text(todo!("translate StringTemplateExpression at Kotlin line 52").trim_indent());
        ViaductSchema::from_type_definition_registry(read_types(sdl))::to_binary_file(self.binary_schema_file);
        self.generated_dir = File::new(self.temp_dir, "generated".to_owned())::todo!("translate CallExpression at Kotlin line 59");
        self.output_archive = File::new(self.temp_dir, "output.zip".to_owned());
        self.pkg_file = File::new(self.temp_dir, "package.txt".to_owned())::todo!("translate CallExpression at Kotlin line 61");
        self.mock_grt_builder = mockk(true);
        mockk_object(GRTClassFilesBuilderBase::companion);
        todo!("translate BinaryExpression at Kotlin line 68");
    }

    pub fn tear_down(&self) {
        unmockk_all();
    }

    pub fn test_successful_execution_with_required_options(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 79");
        SchemaObjectsBytecode::new()::main(vec!["--generated_directory".to_owned(), self.generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--bytecode_worker_number".to_owned(), "0".to_owned()] + vec!["--bytecode_worker_count".to_owned(), "1".to_owned()]);
        todo!("translate CallExpression at Kotlin line 90");
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn test_with_optional_parameters(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 102");
        SchemaObjectsBytecode::new()::main(vec!["--generated_directory".to_owned(), self.generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--bytecode_worker_number".to_owned(), "0".to_owned()] + vec!["--bytecode_worker_count".to_owned(), "1".to_owned()] + vec!["--module_name".to_owned(), "testModule".to_owned()] + vec!["--pkg_for_generated_classes".to_owned(), "com.test.generated".to_owned()] + vec!["--include_ineligible_for_testing_only".to_owned()]);
        todo!("translate CallExpression at Kotlin line 116");
        todo!("translate CallExpression at Kotlin line 117");
    }

    pub fn test_with_package_from_file(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 127");
        SchemaObjectsBytecode::new()::main(vec!["--generated_directory".to_owned(), self.generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--bytecode_worker_number".to_owned(), "0".to_owned()] + vec!["--bytecode_worker_count".to_owned(), "1".to_owned()] + vec!["--pkg_for_generated_classes_as_file".to_owned(), self.pkg_file.absolute_path]);
        todo!("translate CallExpression at Kotlin line 139");
        todo!("translate CallExpression at Kotlin line 140");
    }

    pub fn test_with_output_archive(&self) {
        todo!("translate BinaryExpression at Kotlin line 147");
        SchemaObjectsBytecode::new()::main(vec!["--generated_directory".to_owned(), self.generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--bytecode_worker_number".to_owned(), "0".to_owned()] + vec!["--bytecode_worker_count".to_owned(), "1".to_owned()] + vec!["--output_archive".to_owned(), self.output_archive.absolute_path]);
        todo!("translate CallExpression at Kotlin line 164");
        assert!(self.output_archive.exists());
        assert_false(self.generated_dir.exists());
        JarFile::new(self.output_archive)::todo!("translate CallExpression at Kotlin line 168");
    }
}
