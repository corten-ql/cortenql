// Draft only. Source core/engine/wiring/src/test/kotlin/viaduct/engine/SchemaFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_engine_api::tests::mocks::create_coroutine_interop;

// Kotlin line 27
pub struct SchemaFactoryTest {
    schema_factory: Inferred,
}

impl SchemaFactoryTest {
    pub fn new() -> Self {
        Self { schema_factory: SchemaFactory::new(create_coroutine_interop()) }
    }

    pub fn indexed_plugin_scalars_coerce_literals_and_variables_using_json(&self, temp_dir: Path) {
        let resource = "META-INF/viaduct/final-schema/plugin/dev.example.federation/source/schema.graphqls".to_owned();
        temp_dir.resolve(resource).todo!("translate CallExpression at Kotlin line 35");
        temp_dir.resolve(ViaductResourceIndexes::schema).todo!("translate CallExpression at Kotlin line 39");
        URLClassLoader::new(vec![temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn unattributed_custom_scalars_remain_unsupported_by_from_sdl(&self) {
        todo!("translate CallExpression at Kotlin line 70");
    }
}

pub struct SchemaFactoryTest_PositiveTests {

}

impl SchemaFactoryTest_PositiveTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_successful_schema_creation_from_sdl_string(&self) {
        let valid_schema = todo!("translate StringTemplateExpression at Kotlin line 77").trim_indent();
        let schema = schema_factory.from_sdl(valid_schema);
        assert_not_null(schema);
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 86"));
    }

    pub fn from_resources_loads_exact_schema_resources_from_the_generated_index(&self, temp_dir: Path) {
        let schema_path = "META-INF/viaduct/final-schema/module/example/source/schema.graphqls".to_owned();
        temp_dir.resolve(ViaductResourceIndexes::schema).todo!("translate CallExpression at Kotlin line 94");
        temp_dir.resolve(schema_path).todo!("translate CallExpression at Kotlin line 98");
        URLClassLoader::new(vec![temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 103");
    }

    pub fn test_prebuilt_registry_does_not_add_duplicate_default_components(&self) {
        let registry = SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 117").trim_indent());
        let schema = schema_factory.from_prebuilt_type_definition_registry(registry);
        let hello = schema.schema.query_type.get_field_definition("hello".to_owned());
        assert_not_null(hello);
        assert_not_null(schema.schema.get_directive("resolver".to_owned()));
        assert_not_null(hello.get_applied_directive("resolver".to_owned()));
        assert_null(hello.get_directive("resolver".to_owned()));
    }

    pub fn default_schema_test_full_integration_test_with_from_sdl(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 137").trim_indent();
        let schema = schema_factory.from_sdl(sdl);
        assert_not_null(schema.schema, "Schema should be created successfully".to_owned());
        assert_not_null(schema.schema.get_directive("resolver".to_owned()), "Schema should contain @resolver directive".to_owned());
        assert_not_null(schema.schema.get_directive("backingData".to_owned()), "Schema should contain @backingData directive".to_owned());
        assert_not_null(schema.schema.get_directive("scope".to_owned()), "Schema should contain @scope directive".to_owned());
        assert_not_null(schema.schema.get_type("Node".to_owned()), "Schema should contain Node interface".to_owned());
        assert_not_null(schema.schema.get_type("BackingData".to_owned()), "Schema should contain BackingData scalar".to_owned());
        assert_not_null(schema.schema.query_type, "Schema should have Query root type".to_owned());
        assert_null(schema.schema.mutation_type, "Schema should not have Mutation type".to_owned());
        assert_null(schema.schema.subscription_type, "Schema should not have Subscription type".to_owned());
    }

    pub fn default_schema_test_should_work_with_only_user_defined_types_and_no_root_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 168").trim_indent();
        let schema = schema_factory.from_sdl(sdl);
        assert_not_null(schema.schema, "Schema should be created successfully".to_owned());
        assert_not_null(schema.schema.query_type, "Schema should always have Query type".to_owned());
        assert_null(schema.schema.mutation_type, "Schema should not have Mutation type (no extensions)".to_owned());
        assert_null(schema.schema.subscription_type, "Schema should not have Subscription type (no extensions)".to_owned());
        assert_not_null(schema.schema.get_directive("resolver".to_owned()), "Schema should contain @resolver directive".to_owned());
        assert_not_null(schema.schema.get_directive("backingData".to_owned()), "Schema should contain @backingData directive".to_owned());
        assert_not_null(schema.schema.get_directive("scope".to_owned()), "Schema should contain @scope directive".to_owned());
        assert_null(schema.schema.get_type("Node".to_owned()), "Schema should not contain Node interface".to_owned());
        assert_not_null(schema.schema.get_type("BackingData".to_owned()), "Schema should contain BackingData scalar".to_owned());
    }

    pub fn default_schema_test_should_create_all_root_types_when_all_have_extensions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 196").trim_indent();
        let schema = schema_factory.from_sdl(sdl);
        assert_not_null(schema.schema, "Schema should be created successfully".to_owned());
        assert_not_null(schema.schema.query_type, "Schema should have Query root type".to_owned());
        assert_not_null(schema.schema.mutation_type, "Schema should have Mutation root type".to_owned());
        assert_not_null(schema.schema.subscription_type, "Schema should have Subscription root type".to_owned());
    }

    pub fn schema_level_directives_fall_back_to_schema_generator_and_are_preserved(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 224").trim_indent();
        let schema = schema_factory.from_sdl(sdl);
        let directive_names = schema.schema.schema_applied_directives.todo!("translate CallExpression at Kotlin line 241").to_set();
        assert!(todo!("translate BinaryExpression at Kotlin line 242"), "Base schema directive should be preserved".to_owned());
        assert!(todo!("translate BinaryExpression at Kotlin line 243"), "Schema extension directive should be preserved".to_owned());
    }
}

pub struct SchemaFactoryTest_ErrorTests {

}

impl SchemaFactoryTest_ErrorTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn indexed_parse_errors_retain_resource_ur_ls_causes_and_plugin_source_locations(&self, temp_dir: Path) {
        let first = "META-INF/viaduct/final-schema/plugin/dev.example.plugin/source/types.graphqls".to_owned();
        let second = "META-INF/viaduct/final-schema/module/catalog/generated/dev.example.generator/types.graphqls".to_owned();
        let variants = vec![todo!("translate BinaryExpression at Kotlin line 256"), todo!("translate BinaryExpression at Kotlin line 257")];
        variants.todo!("translate CallExpression at Kotlin line 259");
    }

    pub fn indexed_schema_validation_errors_pass_through_as_schema_problem(&self, temp_dir: Path) {
        let resource = "META-INF/viaduct/final-schema/plugin/dev.example.plugin/source/types.graphqls".to_owned();
        map_of(todo!("translate BinaryExpression at Kotlin line 282"), todo!("translate BinaryExpression at Kotlin line 282")).todo!("translate CallExpression at Kotlin line 282");
        let error = todo!("translate CallExpression at Kotlin line 286");
        todo!("translate BinaryExpression at Kotlin line 290");
    }

    pub fn test_empty_sdl_string_throws_viaduct_schema_load_exception_with_source_info(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 295");
        todo!("translate CallExpression at Kotlin line 299");
    }

    pub fn test_whitespace_only_sdl_string_throws_viaduct_schema_load_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 307");
        todo!("translate BinaryExpression at Kotlin line 311");
    }

    pub fn test_invalid_graph_ql_syntax_throws_viaduct_schema_load_exception_with_source_info(&self) {
        let invalid_schema = "invalid graphql syntax {".to_owned();
        let exception = todo!("translate CallExpression at Kotlin line 318");
        todo!("translate BinaryExpression at Kotlin line 322");
        todo!("translate BinaryExpression at Kotlin line 323");
    }

    pub fn test_schema_validation_errors_pass_through_as_schema_problem(&self) {
        let invalid_schema = todo!("translate StringTemplateExpression at Kotlin line 328").trim_indent();
        todo!("translate CallExpression at Kotlin line 334");
    }

    pub fn test_no_schema_files_found_throws_viaduct_schema_load_exception(&self, temp_dir: Path) {
        temp_dir.resolve(ViaductResourceIndexes::schema).todo!("translate CallExpression at Kotlin line 343");
        let exception = todo!("translate CallExpression at Kotlin line 347");
        todo!("translate BinaryExpression at Kotlin line 357");
        todo!("translate BinaryExpression at Kotlin line 358");
    }

    pub fn from_resources_requires_a_generated_index(&self, temp_dir: Path) {
        let exception = todo!("translate CallExpression at Kotlin line 365");
        todo!("translate BinaryExpression at Kotlin line 371");
        todo!("translate BinaryExpression at Kotlin line 372");
    }

    pub fn default_schema_test_should_error_when_builtin_schema_components_are_redefined(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 377").trim_indent();
        let exception = todo!("translate CallExpression at Kotlin line 395");
        assert!((todo!("translate SafeQualifiedExpression at Kotlin line 400").unwrap_or_else(|| "".to_owned())).contains("cannot be redefined".to_owned()), "Should error when core directives are redefined".to_owned());
    }

    pub fn default_schema_test_should_error_when_manual_query_type_is_defined(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 407").trim_indent();
        let exception = todo!("translate CallExpression at Kotlin line 417");
        assert!((todo!("translate SafeQualifiedExpression at Kotlin line 422").unwrap_or_else(|| "".to_owned())).contains("Root type Query cannot be manually defined".to_owned()), "Should error when Query type is manually defined".to_owned());
    }

    pub fn default_schema_test_should_error_when_manual_root_types_conflict_with_extensions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 429").trim_indent();
        let exception = todo!("translate CallExpression at Kotlin line 447");
        assert!((todo!("translate SafeQualifiedExpression at Kotlin line 452").unwrap_or_else(|| "".to_owned())).contains("Root type Query cannot be manually defined".to_owned()), "Should error when Query definition conflicts with Query extensions".to_owned());
    }
}
