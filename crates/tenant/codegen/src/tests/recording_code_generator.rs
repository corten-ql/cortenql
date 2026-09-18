// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RecordingCodeGenerator.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct RecordingCodeGenerator {
    pub outputs: Inferred,
    pub generated_file: Vec<File>,
}

impl RecordingCodeGenerator {
    pub fn new() -> Self {
        Self { outputs: linked_map_of(), generated_file: vec![] }
    }

    pub fn create_new_file(&self, dependencies: Dependencies, package_name: String, file_name: String, extension_name: String) -> OutputStream {
        todo!("map exception to Result at Kotlin line 22");
    }

    pub fn create_new_file_by_path(&self, dependencies: Dependencies, path: String, extension_name: String) -> OutputStream {
        let key = format!("{}.{}", path, extension_name);
        return todo!("translate ObjectLiteralExpression at Kotlin line 31");
    }

    pub fn associate_with_classes(&self, classes: Vec<KSClassDeclaration>, package_name: String, file_name: String, extension_name: String) {

    }

    pub fn associate(&self, sources: Vec<KSFile>, package_name: String, file_name: String, extension_name: String) {

    }

    pub fn associate_by_path(&self, sources: Vec<KSFile>, path: String, extension_name: String) {

    }
}
