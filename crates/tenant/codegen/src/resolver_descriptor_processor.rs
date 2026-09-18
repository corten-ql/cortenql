// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/ResolverDescriptorProcessor.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct ResolverDescriptorProcessor {
    code_generator: CodeGenerator,
    json_codec: ResolverParamsJsonCodec,
}

impl ResolverDescriptorProcessor {
    pub fn new(code_generator: CodeGenerator, json_codec: ResolverParamsJsonCodec) -> Self {
        Self { code_generator, json_codec }
    }

    pub fn write(&self, source_file: KSFile, descriptor_file: PerSourceDescriptorFile) -> bool {
        if descriptor_file.is_empty() {
            return false;
        };
        let dependencies = Dependencies::new(false, vec![source_file]);
        let output = self.code_generator.create_new_file_by_path(dependencies, build_output_path(source_file), JSON_EXTENSION);
        let json = self.json_codec.encode(descriptor_file);
        OutputStreamWriter::new(output, StandardCharsets::utf_8)::todo!("translate CallExpression at Kotlin line 39");
        return true;
    }

    fn build_output_path(&self, source_file: KSFile) -> String {
        let package_path = source_file.package_name.as_string().replace('.', '/');
        let base_name = source_file.file_name.substring_before_last('.');
        return if package_path.is_blank() {
            format!("{}/{}", descriptor_root, base_name);
        } else {
            format!("{}/{}/{}", descriptor_root, package_path, base_name);
        };
    }
}

pub struct ResolverDescriptorProcessor_Companion {
    pub descriptor_root: String,
    pub json_extension: String,
}

impl ResolverDescriptorProcessor_Companion {
    pub fn new() -> Self {
        Self { descriptor_root: "viaduct-registry".to_owned(), json_extension: "json".to_owned() }
    }
}
