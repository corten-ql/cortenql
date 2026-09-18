// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/ResolverDescriptorProcessorTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct ResolverDescriptorProcessorTest {

}

impl ResolverDescriptorProcessorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn write_stores_descriptor_under_viaduct_registry_package_path(&self) {
        let code_generator = RecordingCodeGenerator::new();
        let writer = ResolverDescriptorProcessor::new(code_generator, ResolverParamsJsonCodec::new());
        writer.write(ks_file("com.example.feature.resolvers".to_owned(), "ExampleNodeResolver.kt".to_owned()), PerSourceDescriptorFile::new(vec![ResolverParams::Node::new("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNodeResolver".to_owned(), false, false)], vec![]));
        assert_eq!(set_of("viaduct-registry/com/example/feature/resolvers/ExampleNodeResolver.json".to_owned()), code_generator.outputs.keys);
        let json = code_generator.outputs.get_value("viaduct-registry/com/example/feature/resolvers/ExampleNodeResolver.json".to_owned());
        assert!(json.contains("\"typeName\" : \"ExampleNode\"".to_owned()), json);
        assert!(json.contains("\"implFqn\" : \"com.example.feature.resolvers.ExampleNodeResolver\"".to_owned()), json);
    }

    pub fn write_stores_descriptor_under_viaduct_registry_root_when_package_is_blank(&self) {
        let code_generator = RecordingCodeGenerator::new();
        let writer = ResolverDescriptorProcessor::new(code_generator, ResolverParamsJsonCodec::new());
        writer.write(ks_file("".to_owned(), "RootResolver.kt".to_owned()), PerSourceDescriptorFile::new(vec![ResolverParams::Node::new("RootResolver".to_owned(), "RootType".to_owned(), "resolverbases.NodeResolvers.RootType".to_owned(), "RootResolver".to_owned(), false, false)], vec![]));
        assert_eq!(set_of("viaduct-registry/RootResolver.json".to_owned()), code_generator.outputs.keys);
    }

    pub fn write_skips_empty_descriptor(&self) {
        let code_generator = RecordingCodeGenerator::new();
        let writer = ResolverDescriptorProcessor::new(code_generator, ResolverParamsJsonCodec::new());
        writer.write(ks_file("com.example.feature.resolvers".to_owned(), "ExampleNodeResolver.kt".to_owned()), PerSourceDescriptorFile::new(vec![], vec![]));
        assert!(code_generator.outputs.is_empty());
    }
}

// Kotlin line 112
fn ks_file(package_name: String, file_name: String) -> KSFile {
    let ks_name = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 116");
    return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 129");
}

// Kotlin line 142
fn unsupported(name: String) -> ! {
    todo!("map exception to Result at Kotlin line 143");
}
