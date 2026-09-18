// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/ViaductGenerator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::args::Args;
use crate::field_resolver_generator::generate_field_resolvers;
use crate::node_resolver_generator::generate_node_resolvers;
use crate::flag_file_reader_util::has_binary_schema_flag;
use crate::flag_file_reader_util::should_use_binary_schema;

// Kotlin line 24
pub struct ViaductGenerator {
    tenant_pkg: String,
    tenant_package: Option<String>,
    modern_module_generated_dir: Option<File>,
    modern_module_output_archive: Option<File>,
    metainf_generated_dir: Option<File>,
    metainf_output_archive: Option<File>,
    schema_root: Option<File>,
    schema_files: Vec<File>,
    binary_schema_file: Option<File>,
    flag_file: Option<File>,
    resolver_generated_dir: File,
    resolver_output_archive: Option<File>,
    tenant_package_prefix: Option<String>,
    tenant_package_prefix_in_file: Option<File>,
    tenant_from_source_name_regex: Option<String>,
    tenant_schema_module_prefix: Option<String>,
    is_feature_app_test: bool,
}

impl ViaductGenerator {
    pub fn new() -> Self {
        Self { tenant_pkg: todo!("derive property at Kotlin line 28"), tenant_package: todo!("derive property at Kotlin line 30"), modern_module_generated_dir: todo!("derive property at Kotlin line 31"), modern_module_output_archive: todo!("derive property at Kotlin line 33"), metainf_generated_dir: todo!("derive property at Kotlin line 35"), metainf_output_archive: todo!("derive property at Kotlin line 37"), schema_root: todo!("derive property at Kotlin line 40"), schema_files: todo!("derive property at Kotlin line 42"), binary_schema_file: todo!("derive property at Kotlin line 44"), flag_file: todo!("derive property at Kotlin line 46"), resolver_generated_dir: todo!("derive property at Kotlin line 49"), resolver_output_archive: todo!("derive property at Kotlin line 52"), tenant_package_prefix: todo!("derive property at Kotlin line 55"), tenant_package_prefix_in_file: todo!("derive property at Kotlin line 56"), tenant_from_source_name_regex: todo!("derive property at Kotlin line 58"), tenant_schema_module_prefix: todo!("derive property at Kotlin line 60"), is_feature_app_test: todo!("derive property at Kotlin line 62") }
    }

    pub fn run(&self) {
        let archives_null_count = vec![self.modern_module_output_archive, self.metainf_output_archive, self.resolver_output_archive].todo!("translate CallExpression at Kotlin line 65");
        todo!("translate CallExpression at Kotlin line 66");
        if has_binary_schema_flag(self.flag_file) {
            todo!("translate CallExpression at Kotlin line 72");
        };
        let use_binary = should_use_binary_schema(self.flag_file);
        let schema = if use_binary {
            ViaductSchema::from_binary_file(todo!("translate PostfixExpression at Kotlin line 79"));
        } else {
            todo!("translate SafeQualifiedExpression at Kotlin line 81").unwrap_or_else(|| ViaductSchema::from_type_definition_registry(self.schema_files));
        };
        cfg.module_extractor = if !self.tenant_from_source_name_regex.is_null_or_empty() {
            Regex::new(todo!("translate PostfixExpression at Kotlin line 86"));
        } else {
            BUILD_TIME_MODULE_EXTRACTOR;
        };
        let tenant_package = tenant_package.unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 93")).unwrap_or_else(|| vec![self.tenant_package_prefix, self.tenant_pkg.replace("_".to_owned(), ".".to_owned())].todo!("translate CallExpression at Kotlin line 94").join_to_string(".".to_owned()));
        let package_prefix_for_tenant = todo!("translate SafeQualifiedExpression at Kotlin line 95").unwrap_or_else(|| todo!("translate PostfixExpression at Kotlin line 95"));
        let grt_packages = if self.is_feature_app_test { tenant_package } else { "viaduct.api.grts".to_owned() };
        let args = Args::new(tenant_package, package_prefix_for_tenant, self.tenant_pkg, self.tenant_schema_module_prefix, grt_packages, self.modern_module_generated_dir, self.metainf_generated_dir, self.resolver_generated_dir, self.is_feature_app_test, viaduct.tenant.codegen.bytecode.config.ViaductBaseTypeMapper::new(schema));
        if self.resolver_generated_dir.exists() { self.resolver_generated_dir.delete_recursively() };
        self.resolver_generated_dir.mkdirs();
        todo!("translate SafeQualifiedExpression at Kotlin line 113");
        todo!("translate SafeQualifiedExpression at Kotlin line 117");
        schema.generate_field_resolvers(args);
        schema.generate_node_resolvers(args);
        todo!("translate SafeQualifiedExpression at Kotlin line 125");
        todo!("translate SafeQualifiedExpression at Kotlin line 129");
        todo!("translate SafeQualifiedExpression at Kotlin line 133");
        cfg.module_extractor = BUILD_TIME_MODULE_EXTRACTOR;
    }

    fn unquote_regex_pattern(&self, pattern: String) -> Inferred { todo!("translate WhenExpression at Kotlin line 142") }
}

pub struct ViaductGenerator_Main {

}

impl ViaductGenerator_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { ViaductGenerator::new()::main(args) }
}
