// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/SchemaObjectsBytecode.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::code_gen_args::CodeGenArgs;
use crate::grt_class_files_builder_base::GRTClassFilesBuilderBase;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::viaduct_schema_extensions::tenant_module;
use crate::scope_and_tenant_local_schema_filter::ScopeAndTenantLocalSchemaFilter;
use crate::flag_file_reader_util::has_binary_schema_flag;
use crate::flag_file_reader_util::should_use_binary_schema;
use vd_shared_utils::timer::Timer;

// Kotlin line 27
pub struct SchemaObjectsBytecode {
    generated_dir: File,
    output_archive: Option<File>,
    schema_root: Option<File>,
    schema_files: Vec<File>,
    binary_schema_file: Option<File>,
    module_name: Option<String>,
    pkg_for_generated_classes: String,
    pkg_for_generated_classes_as_file: Option<File>,
    worker_number: i32,
    worker_count: i32,
    applied_scopes: Option<Vec<String>>,
    include_ineligible_for_testing_only: bool,
    pub compilation_schema: Option<File>,
    pub compilation_schema_binary: Option<File>,
    pub flag_file: Option<File>,
    generated_tenant_modules: Option<Vec<String>>,
}

impl SchemaObjectsBytecode {
    pub fn new() -> Self {
        Self { generated_dir: todo!("derive property at Kotlin line 36"), output_archive: todo!("derive property at Kotlin line 40"), schema_root: todo!("derive property at Kotlin line 43"), schema_files: todo!("derive property at Kotlin line 44"), binary_schema_file: todo!("derive property at Kotlin line 47"), module_name: todo!("derive property at Kotlin line 50"), pkg_for_generated_classes: todo!("derive property at Kotlin line 52"), pkg_for_generated_classes_as_file: todo!("derive property at Kotlin line 55"), worker_number: todo!("derive property at Kotlin line 60"), worker_count: todo!("derive property at Kotlin line 61"), applied_scopes: todo!("derive property at Kotlin line 63"), include_ineligible_for_testing_only: todo!("derive property at Kotlin line 65"), compilation_schema: todo!("derive property at Kotlin line 71"), compilation_schema_binary: todo!("derive property at Kotlin line 72"), flag_file: todo!("derive property at Kotlin line 73"), generated_tenant_modules: todo!("derive property at Kotlin line 75") }
    }

    pub fn run(&self) {
        if has_binary_schema_flag(self.flag_file) {
            todo!("translate CallExpression at Kotlin line 84");
        } else {
            todo!("translate CallExpression at Kotlin line 88");
        };
        if self.generated_dir.exists() { self.generated_dir.delete_recursively() };
        self.generated_dir.mkdirs();
        let scope_set = todo!("translate SafeQualifiedExpression at Kotlin line 95");
        let timer = Timer::new();
        let use_binary = should_use_binary_schema(self.flag_file);
        let schema = timer.todo!("translate CallExpression at Kotlin line 99").todo!("translate CallExpression at Kotlin line 112");
        let codegen_args = CodeGenArgs::new(self.module_name, todo!("translate SafeQualifiedExpression at Kotlin line 122").unwrap_or_else(|| self.pkg_for_generated_classes), self.include_ineligible_for_testing_only, scope_set.is_null_or_empty(), None, self.worker_number, self.worker_count, timer, ViaductBaseTypeMapper::new(schema), generated_type_names_allowlist_for_tenant_modules(schema));
        let grt_builder = GRTClassFilesBuilderBase::builder_from(codegen_args);
        timer.todo!("translate CallExpression at Kotlin line 135");
        timer.todo!("translate CallExpression at Kotlin line 139");
        timer.todo!("translate CallExpression at Kotlin line 143");
        if self.module_name == "replace with module name (e.g. 'presentation') to report timing via exception".to_owned() {
            timer.report_via_exception();
        };
    }

    fn generated_type_names_allowlist_for_tenant_modules(&self, schema: ViaductSchema) -> Option<HashSet<String>> {
        let tenant_modules = self.generated_tenant_modules.or_empty().map(todo!("translate CallableReferenceExpression at Kotlin line 159")).filter(todo!("translate CallableReferenceExpression at Kotlin line 160")).to_set();
        if tenant_modules.is_empty() { return None };
        let type_names = schema.types.values.todo!("translate CallExpression at Kotlin line 165").map(todo!("translate CallableReferenceExpression at Kotlin line 166")).to_set();
        return type_names;
    }

    fn is_in_tenant_modules(&self, tenant_modules: HashSet<String>) -> bool {
        return todo!("translate BinaryExpression at Kotlin line 172") || todo!("translate WhenExpression at Kotlin line 173");
    }
}

pub struct SchemaObjectsBytecode_Companion {
    default_manifest: String,
}

impl SchemaObjectsBytecode_Companion {
    pub fn new() -> Self {
        Self { default_manifest: "Manifest-Version: 1.0\r\nCreated-By: singlejar\r\n\r\n".to_owned() }
    }
}

pub struct SchemaObjectsBytecode_Main {

}

impl SchemaObjectsBytecode_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { SchemaObjectsBytecode::new()::main(args) }
}
