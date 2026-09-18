// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/AssembleTenantModuleConfigFile.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct AssembleTenantModuleConfigFile {
    descriptor_dir: File,
    tenant_package: String,
    tenant_package_prefix: Option<String>,
    tenant_metadata_file: Option<File>,
    executor_factory: String,
    api_name: String,
    generator_plugin_id: String,
    schema_binary: Option<File>,
    schema_root: Option<File>,
    schema_files: Vec<File>,
    forbidden_selection_directives: Vec<String>,
    output_dir: File,
}

impl AssembleTenantModuleConfigFile {
    pub fn new() -> Self {
        Self { descriptor_dir: todo!("derive property at Kotlin line 27"), tenant_package: todo!("derive property at Kotlin line 31"), tenant_package_prefix: todo!("derive property at Kotlin line 34"), tenant_metadata_file: todo!("derive property at Kotlin line 36"), executor_factory: todo!("derive property at Kotlin line 41"), api_name: todo!("derive property at Kotlin line 44"), generator_plugin_id: todo!("derive property at Kotlin line 57"), schema_binary: todo!("derive property at Kotlin line 60"), schema_root: todo!("derive property at Kotlin line 63"), schema_files: todo!("derive property at Kotlin line 65"), forbidden_selection_directives: todo!("derive property at Kotlin line 70"), output_dir: todo!("derive property at Kotlin line 78") }
    }

    pub fn run(&self) {
        self.descriptor_dir.walk_top_down().todo!("translate CallExpression at Kotlin line 84").todo!("translate CallExpression at Kotlin line 85");
        let descriptor_jsons = self.descriptor_dir.walk_top_down().todo!("translate CallExpression at Kotlin line 88").todo!("translate CallExpression at Kotlin line 89").map(todo!("translate CallableReferenceExpression at Kotlin line 90")).to_list();
        TenantModuleConfigAssembler::write_registry(descriptor_jsons, self.executor_factory, self.api_name, self.generator_plugin_id, self.tenant_package, self.tenant_package_prefix, TenantModuleConfigAssembler::read_tenant_metadata(self.tenant_metadata_file), self.schema_binary, self.schema_files, self.schema_root, self.output_dir, self.forbidden_selection_directives.to_set());
    }
}

pub struct AssembleTenantModuleConfigFile_Main {

}

impl AssembleTenantModuleConfigFile_Main {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) -> Inferred { AssembleTenantModuleConfigFile::new()::main(args) }
}
