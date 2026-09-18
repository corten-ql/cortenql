// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/KotlinCodegenGoldenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_graphql::type_definition_registry_extensions::Predicates;
use vd_shared_graphql::type_definition_registry_extensions::to_sdl;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::kotlin_code_gen_args::KotlinCodeGenArgs;
use crate::kotlin_grt_files_builder::KotlinGRTFilesBuilder;
use vd_shared_utils::timer::Timer;

// Kotlin line 19
pub trait KotlinCodegenGoldenTest {
    fn temp_dir(&self) -> File;
    fn grt_and_resolver_output_matches_golden_snapshot(&self) {
        let schema = load_schema_with_defaults();
        let grt_dir = File::new(self.temp_dir, "grts".to_owned())::todo!("translate CallExpression at Kotlin line 61");
        let resolver_dir = File::new(self.temp_dir, "resolvers".to_owned())::todo!("translate CallExpression at Kotlin line 62");
        KotlinGRTFilesBuilder::builder_from(KotlinCodeGenArgs::new(GRT_PACKAGE, grt_dir, Timer::new(), ViaductBaseTypeMapper::new(schema)))::add_all(schema);
        let resolver_args = Args::new(TENANT_PACKAGE, TENANT_PACKAGE_PREFIX, "golden".to_owned(), GRT_PACKAGE, None, None, resolver_dir, true, ViaductBaseTypeMapper::new(schema));
        schema.generate_field_resolvers(resolver_args);
        schema.generate_node_resolvers(resolver_args);
        let generated = read_generated_tree(grt_dir, "grts".to_owned()) + read_generated_tree(resolver_dir, "resolvers".to_owned());
        if is_regenerating() {
            rewrite_golden_files(generated);
            return;
        };
        assert_output_matches_golden(generated);
    }
    fn read_generated_tree(&self, root: File, prefix: String) -> Vec<GeneratedFile> { root.walk_top_down().todo!("translate CallExpression at Kotlin line 109").todo!("translate CallExpression at Kotlin line 110").todo!("translate CallExpression at Kotlin line 114").to_list() }
    fn assert_output_matches_golden(&self, generated: Vec<GeneratedFile>) {
        let golden_paths = list_golden_relative_paths().sorted();
        let generated_paths = generated.todo!("translate CallExpression at Kotlin line 119").sorted();
        assert_eq!(golden_paths, generated_paths, "Set of generated files differs from golden snapshot. If this is an intentional ".to_owned() + format!("codegen change, regenerate with -D{}=true.", regenerate_property));
        todo!("translate ForExpression at Kotlin line 130");
    }
    fn load_schema_with_defaults(&self) -> ViaductSchema {
        let raw = todo!("translate SafeQualifiedExpression at Kotlin line 150").unwrap_or_else(|| error(format!("Resource not found on classpath: {}", schema_resource)));
        let registry = SchemaParser::new()::parse(raw);
        DefaultSchemaFactory::add_defaults(registry, DefaultSchemaFactory::include_node_schema::if_used, DefaultSchemaFactory::include_node_schema::if_used, false, false, false);
        let sdl = registry.to_sdl(Predicates::always_true(), Predicates::always_true());
        return ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
    }
    fn is_regenerating(&self) -> bool { System::get_property(REGENERATE_PROPERTY, "false".to_owned())::to_boolean() }
    fn rewrite_golden_files(&self, generated: Vec<GeneratedFile>) {
        if GOLDEN_DIR::exists() { GOLDEN_DIR::delete_recursively() };
        GOLDEN_DIR::mkdirs();
        todo!("translate ForExpression at Kotlin line 176");
    }
    fn list_golden_relative_paths(&self) -> Vec<String> { (todo!("translate ClassLiteralExpression at Kotlin line 191").java.class_loader.get_resource_as_stream(format!("{}.index", golden_resource_prefix)).unwrap_or_else(|| error("Golden index not found on classpath".to_owned()))).buffered_reader().todo!("translate CallExpression at Kotlin line 194") }
    fn read_golden(&self, relative_path: String) -> String {
        let resource_path = format!("{}/{}", golden_resource_prefix, relative_path);
        let stream = todo!("translate ClassLiteralExpression at Kotlin line 198").java.class_loader.get_resource_as_stream(resource_path).unwrap_or_else(|| error(format!("Golden not found on classpath: {}", resource_path)));
        return stream.buffered_reader().todo!("translate CallExpression at Kotlin line 200").replace("\r\n".to_owned(), "\n".to_owned());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KotlinCodegenGoldenTest_GeneratedFile {
    pub relative_path: String,
    pub content: String,
}

impl KotlinCodegenGoldenTest_GeneratedFile {
    pub fn new(relative_path: String, content: String) -> Self {
        Self { relative_path, content }
    }
}

pub struct KotlinCodegenGoldenTest_Companion {
    schema_resource: String,
    grt_package: String,
    tenant_package: String,
    tenant_package_prefix: String,
    regenerate_property: String,
    golden_resource_prefix: String,
    golden_dir: Inferred,
}

impl KotlinCodegenGoldenTest_Companion {
    pub fn new() -> Self {
        Self { schema_resource: "golden/golden_schema.graphqls".to_owned(), grt_package: "viaduct.api.grts".to_owned(), tenant_package: "com.example.tenant".to_owned(), tenant_package_prefix: "com.example".to_owned(), regenerate_property: "viaduct.codegen.golden.regenerate".to_owned(), golden_resource_prefix: "golden/expected".to_owned(), golden_dir: Path::new("src".to_owned(), "test".to_owned(), "resources".to_owned(), "golden".to_owned(), "expected".to_owned())::to_file() }
    }
}
