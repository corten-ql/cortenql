// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/AssembleTenantModuleConfigJar.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 16
pub struct AssembleTenantModuleConfigJar {
    descriptor_jars_list: File,
    tenant_package: String,
    tenant_package_prefix: Option<String>,
    tenant_metadata_file: Option<File>,
    schema_root: Option<File>,
    schema_files: Vec<File>,
    schema_binary: Option<File>,
    executor_factory: String,
    api_name: String,
    generator_plugin_id: String,
    require_non_empty: bool,
    forbidden_selection_directives: Vec<String>,
    output_jar: File,
}

impl AssembleTenantModuleConfigJar {
    pub fn new() -> Self {
        Self { descriptor_jars_list: todo!("derive property at Kotlin line 23"), tenant_package: todo!("derive property at Kotlin line 27"), tenant_package_prefix: todo!("derive property at Kotlin line 30"), tenant_metadata_file: todo!("derive property at Kotlin line 32"), schema_root: todo!("derive property at Kotlin line 37"), schema_files: todo!("derive property at Kotlin line 39"), schema_binary: todo!("derive property at Kotlin line 44"), executor_factory: todo!("derive property at Kotlin line 47"), api_name: todo!("derive property at Kotlin line 55"), generator_plugin_id: todo!("derive property at Kotlin line 66"), require_non_empty: todo!("derive property at Kotlin line 69"), forbidden_selection_directives: todo!("derive property at Kotlin line 76"), output_jar: todo!("derive property at Kotlin line 84") }
    }

    pub fn run(&self) {
        let descriptor_jsons = read_descriptor_jsons();
        if self.require_non_empty && descriptor_jsons.is_empty() {
            todo!("map exception to Result at Kotlin line 92");
        };
        let output_dir = Files::create_temp_directory("tenant-module-config".to_owned())::to_file();
        todo!("translate TryExpression at Kotlin line 101");
    }

    fn read_descriptor_jsons(&self) -> Vec<String> {
        let descriptor_entry_prefix = todo!("translate StringTemplateExpression at Kotlin line 127");
        let descriptor_jsons_by_entry = linked_map_of();
        self.descriptor_jars_list.read_lines().map(todo!("translate CallableReferenceExpression at Kotlin line 131")).filter(todo!("translate CallableReferenceExpression at Kotlin line 132")).map(todo!("translate CallableReferenceExpression at Kotlin line 133")).sorted_by(todo!("translate CallableReferenceExpression at Kotlin line 134")).todo!("translate CallExpression at Kotlin line 135");
        return descriptor_jsons_by_entry.entries.todo!("translate CallExpression at Kotlin line 147").todo!("translate CallExpression at Kotlin line 148");
    }

    fn entry_names_starting_with(&self, prefix: String) -> Vec<String> {
        let names = vec![];
        let entries = entries();
        todo!("translate WhileExpression at Kotlin line 154");
        return names.sorted();
    }
}

pub struct AssembleTenantModuleConfigJar_Companion {
    pub ksp_descriptor_subdir: String,
    pub modern_kotlin_executor_factory: String,
}

impl AssembleTenantModuleConfigJar_Companion {
    pub fn new() -> Self {
        Self { ksp_descriptor_subdir: "viaduct-registry".to_owned(), modern_kotlin_executor_factory: "viaduct.tenant.runtime.bootstrap.ViaductModernExecutorFactory".to_owned() }
    }
}

pub struct AssembleTenantModuleConfigJar_Main {

}

impl AssembleTenantModuleConfigJar_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { AssembleTenantModuleConfigJar::new()::main(args) }
}
