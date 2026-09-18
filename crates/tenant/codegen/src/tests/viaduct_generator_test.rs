// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/ViaductGeneratorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::args::Args;
use crate::field_resolver_generator::generate_field_resolvers;
use crate::node_resolver_generator::generate_node_resolvers;

// Kotlin line 30
pub struct ViaductGeneratorTest {
    temp_dir: File,
    schema_file: File,
    binary_schema_file: File,
    flag_file: File,
    modern_module_generated_dir: File,
    modern_module_output_archive: File,
    metainf_generated_dir: File,
    metainf_output_archive: File,
    resolver_generated_dir: File,
    resolver_output_archive: File,
    tenant_package_prefix_file: File,
}

impl ViaductGeneratorTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 31"), schema_file: todo!("derive property at Kotlin line 33"), binary_schema_file: todo!("derive property at Kotlin line 34"), flag_file: todo!("derive property at Kotlin line 35"), modern_module_generated_dir: todo!("derive property at Kotlin line 36"), modern_module_output_archive: todo!("derive property at Kotlin line 37"), metainf_generated_dir: todo!("derive property at Kotlin line 38"), metainf_output_archive: todo!("derive property at Kotlin line 39"), resolver_generated_dir: todo!("derive property at Kotlin line 40"), resolver_output_archive: todo!("derive property at Kotlin line 41"), tenant_package_prefix_file: todo!("derive property at Kotlin line 42") }
    }

    pub fn setup(&self) {
        clear_all_mocks();
        let sdl = "type Query { hello: String }".to_owned();
        self.binary_schema_file = File::new(self.temp_dir, "schema.bgql".to_owned())::todo!("translate CallExpression at Kotlin line 48");
        self.schema_file = File::new(self.temp_dir, "schema.gql".to_owned())::todo!("translate CallExpression at Kotlin line 51");
        self.flag_file = File::new(self.temp_dir, "viaduct_build_flags.bzl".to_owned())::todo!("translate CallExpression at Kotlin line 55");
        self.schema_file.write_text(sdl);
        self.flag_file.write_text(todo!("translate StringTemplateExpression at Kotlin line 60").trim_indent());
        ViaductSchema::from_graph_ql_schema(vec![self.schema_file])::to_binary_file(self.binary_schema_file);
        self.modern_module_generated_dir = File::new(self.temp_dir, "modern_module_generated".to_owned())::todo!("translate CallExpression at Kotlin line 67");
        self.metainf_generated_dir = File::new(self.temp_dir, "metainf_generated".to_owned())::todo!("translate CallExpression at Kotlin line 68");
        self.resolver_generated_dir = File::new(self.temp_dir, "resolver_generated".to_owned())::todo!("translate CallExpression at Kotlin line 69");
        self.modern_module_output_archive = File::new(self.temp_dir, "modern_module_output.zip".to_owned());
        self.metainf_output_archive = File::new(self.temp_dir, "metainf_output.zip".to_owned());
        self.resolver_output_archive = File::new(self.temp_dir, "resolver_output.zip".to_owned());
        self.tenant_package_prefix_file = File::new(self.temp_dir, "tenant_package_prefix.txt".to_owned())::todo!("translate CallExpression at Kotlin line 75");
        mockk_static("viaduct.graphql.schema.graphqljava.extensions.FactoryKt".to_owned());
        mockk_static("viaduct.tenant.codegen.kotlingen.FieldResolverGeneratorKt".to_owned());
        mockk_static("viaduct.tenant.codegen.kotlingen.NodeResolverGeneratorKt".to_owned());
        mockk_static("viaduct.tenant.codegen.util.ZipUtil".to_owned());
        let mock_schema = mockk();
        todo!("translate BinaryExpression at Kotlin line 87");
        todo!("translate BinaryExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 95");
    }

    pub fn tear_down(&self) {
        unmockk_all();
    }

    pub fn test_successful_execution_with_required_options_passes_correct_args_to_codegen(&self) {
        let field_resolver_args_slot = slot();
        let node_resolver_args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()]);
        todo!("translate CallExpression at Kotlin line 122");
        todo!("translate CallExpression at Kotlin line 123");
        todo!("translate CallExpression at Kotlin line 125");
        todo!("translate CallExpression at Kotlin line 135");
    }

    pub fn empty_package_prefix_preserves_the_full_dotted_tenant_package(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 144");
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "catalog.pricing".to_owned(), "--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path, "--schema_files".to_owned(), self.schema_file.absolute_path, "--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path, "--flag_file".to_owned(), self.flag_file.absolute_path, "--tenant_package_prefix".to_owned(), "".to_owned()]);
        assert_eq!("catalog.pricing".to_owned(), args_slot.captured.tenant_package);
    }

    pub fn test_with_tenant_package_prefix_from_file(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 167");
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()] + vec!["--tenant_package_prefix_in_file".to_owned(), self.tenant_package_prefix_file.absolute_path]);
        todo!("translate CallExpression at Kotlin line 181");
        todo!("translate CallExpression at Kotlin line 182");
    }

    pub fn test_with_feature_app_test_flag(&self) {
        let args_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 192");
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()] + vec!["--isFeatureAppTest".to_owned()]);
        todo!("translate CallExpression at Kotlin line 206");
        todo!("translate CallExpression at Kotlin line 207");
    }

    pub fn test_with_tenant_from_source_name_regex(&self) {
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()] + vec!["--tenant_from_source_name_regex".to_owned(), "test_regex".to_owned()]);
        todo!("translate CallExpression at Kotlin line 227");
        todo!("translate CallExpression at Kotlin line 228");
    }

    pub fn test_partial_archive_specification_throws_error(&self) {
        todo!("translate CallExpression at Kotlin line 233");
    }

    pub fn test_multiple_schema_files(&self) {
        self.flag_file.write_text(todo!("translate StringTemplateExpression at Kotlin line 252").trim_indent());
        let schema_file2 = File::new(self.temp_dir, "schema2.graphql".to_owned())::todo!("translate CallExpression at Kotlin line 258");
        let no_binary_flag_file = File::new(self.temp_dir, "no_binary_flags.bzl".to_owned())::todo!("translate CallExpression at Kotlin line 263");
        let files_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 274");
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 289")] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), no_binary_flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()]);
        todo!("translate CallExpression at Kotlin line 295");
        todo!("translate CallExpression at Kotlin line 296");
    }

    pub fn test_regex_pattern_unquoting(&self) {
        ViaductGenerator::new()::main(vec!["--tenant_pkg".to_owned(), "test_tenant".to_owned()] + vec!["--modern_module_generated_directory".to_owned(), self.modern_module_generated_dir.absolute_path] + vec!["--metainf_generated_directory".to_owned(), self.metainf_generated_dir.absolute_path] + vec!["--resolver_generated_directory".to_owned(), self.resolver_generated_dir.absolute_path] + vec!["--schema_files".to_owned(), self.schema_file.absolute_path] + vec!["--binary_schema_file".to_owned(), self.binary_schema_file.absolute_path] + vec!["--flag_file".to_owned(), self.flag_file.absolute_path] + vec!["--tenant_package_prefix".to_owned(), "com.test".to_owned()] + vec!["--tenant_from_source_name_regex".to_owned(), "\"quoted_regex\"".to_owned()]);
        todo!("translate CallExpression at Kotlin line 317");
        todo!("translate CallExpression at Kotlin line 318");
    }
}
