// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/CompilationSchemaWrapperKtUtils.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct CompilationSchemaWrapperKtUtils {
    pub compilation_schema_wrapper_kt_file: String,
}

impl CompilationSchemaWrapperKtUtils {
    pub fn new() -> Self {
        Self { compilation_schema_wrapper_kt_file: "compilation_schema_wrapper_class.kt".to_owned() }
    }

    pub fn create_compilation_schema_sdl_wrapper_kt(&self, schema_sdl: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent() }

    pub fn unwrap_compilation_schema_sdl_from_wrapper_kt(&self, wrapper_kt_file: File) -> Inferred { wrapper_kt_file.read_text().substring_before_last("\n*/".to_owned()).substring_after_last("/**\n*".to_owned()) }
}
