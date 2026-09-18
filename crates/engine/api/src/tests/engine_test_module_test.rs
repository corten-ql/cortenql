// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/EngineTestModuleTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::coordinate::Coordinate;

// Kotlin line 14
pub struct EngineTestModuleTest {

}

impl EngineTestModuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn dsl_builds_engine_test_module_with_field_resolvers(&self) {
        let module = todo!("translate CallExpression at Kotlin line 32");
        let fields = module.field_resolver_executors.to_list();
        assert_eq!(2, fields.len());
        assert_eq!(Coordinate::new("Test".to_owned(), "i".to_owned()), fields[0].first);
        assert_eq!(Coordinate::new("Test".to_owned(), "j".to_owned()), fields[1].first);
    }

    pub fn dsl_builds_engine_test_module_with_node_resolvers(&self) {
        let module = todo!("translate CallExpression at Kotlin line 49");
        let nodes = module.node_resolver_executors.to_list();
        assert_eq!(1, nodes.len());
        assert_eq!("Test".to_owned(), nodes[0].first);
    }

    pub fn dsl_builds_engine_test_module_with_checkers(&self) {
        let module = todo!("translate CallExpression at Kotlin line 64");
        assert_eq!(1, module.checker_executors.len());
        assert_not_null(module.checker_executors[Coordinate::new("Test".to_owned(), "i".to_owned())]);
    }

    pub fn dsl_builds_engine_test_module_with_type_checkers(&self) {
        let module = todo!("translate CallExpression at Kotlin line 77");
        assert_eq!(1, module.type_checker_executors.len());
        assert_not_null(module.type_checker_executors["Test".to_owned()]);
    }

    pub fn build_execution_registry_config_file_preserves_field_executor_metadata(&self) {
        let module = todo!("translate CallExpression at Kotlin line 92");
        let config = module.build_execution_registry_config_file();
        assert_eq!(1, config.fields.len());
        let entry = config.fields[0];
        assert_eq!("Test".to_owned(), entry.type_name);
        assert_eq!("i".to_owned(), entry.field_name);
        assert_eq!("my-resolver".to_owned(), entry.attribution);
        assert_eq!(false, entry.is_batching);
        assert_null(entry.object_selections);
        assert_null(entry.query_selections);
        assert_eq!(HashMap::new(), entry.tenant_api_data);
    }

    pub fn build_execution_registry_config_file_preserves_node_executor_metadata(&self) {
        let module = todo!("translate CallExpression at Kotlin line 115");
        let config = module.build_execution_registry_config_file();
        assert_eq!(1, config.nodes.len());
        let entry = config.nodes[0];
        assert_eq!("Test".to_owned(), entry.type_name);
        assert_eq!(true, entry.is_batching);
        assert_eq!(HashMap::new(), entry.tenant_api_data);
    }

    pub fn mock_executor_factory_gets_stored_executors_from_its_injected_registry(&self) {
        let module = todo!("translate CallExpression at Kotlin line 133");
        let config = module.build_execution_registry_config_file();
        let code_injector = todo!("translate CallExpression at Kotlin line 143");
        let factory = MockExecutorFactory::new(code_injector, config);
        let field_executor = factory.create_field_resolver_executor(config.fields[0], module.full_schema);
        let original_field_executor = module.field_resolver_executors.first().second;
        assert_eq!(original_field_executor, field_executor);
        let node_executor = factory.create_node_resolver_executor(config.nodes[0], module.full_schema);
        let original_node_executor = module.node_resolver_executors.first().second;
        assert_eq!(original_node_executor, node_executor);
    }

    pub fn off_schema_field_resolver_fails_fast(&self) {
        todo!("translate CallExpression at Kotlin line 159");
    }

    pub fn off_schema_node_resolver_fails_fast(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 168");
        todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn run_feature_test_smoke_test(&self) {
        todo!("translate CallExpression at Kotlin line 185").todo!("translate CallExpression at Kotlin line 193");
    }

    pub fn run_feature_test_with_scoped_schema(&self) {
        let full_sdl = todo!("translate StringTemplateExpression at Kotlin line 200");
        let module = todo!("translate CallExpression at Kotlin line 206");
        let scoped_schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 211"));
        module.todo!("translate CallExpression at Kotlin line 217");
    }

    pub fn run_feature_test_with_engine_config(&self) {
        todo!("translate CallExpression at Kotlin line 224").todo!("translate CallExpression at Kotlin line 232");
    }

    pub fn run_feature_test_without_default_query_node_resolvers(&self) {
        todo!("translate CallExpression at Kotlin line 239").todo!("translate CallExpression at Kotlin line 247");
    }

    pub fn run_feature_test_preserves_resolver_metadata_identity(&self) {
        todo!("translate CallExpression at Kotlin line 254").todo!("translate CallExpression at Kotlin line 267");
    }

    pub fn run_feature_test_with_node_resolver(&self) {
        let global_id = java.util.base64.get_encoder().encode_to_string("Foo:123".to_owned().to_byte_array());
        todo!("translate CallExpression at Kotlin line 275").todo!("translate CallExpression at Kotlin line 288");
    }

    pub fn full_schema_is_accessible_before_run_feature_test(&self) {
        let module = todo!("translate CallExpression at Kotlin line 296");
        assert_not_null(module.full_schema);
        assert_not_null(module.full_schema.schema.get_object_type("Query".to_owned()));
        module.todo!("translate CallExpression at Kotlin line 307");
    }

    pub fn invoke_with_engine_schema(&self) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 315"));
        let module = todo!("translate CallExpression at Kotlin line 321");
        module.todo!("translate CallExpression at Kotlin line 324");
    }
}

pub struct EngineTestModuleTest_Companion {
    schema_sdl: String,
}

impl EngineTestModuleTest_Companion {
    pub fn new() -> Self {
        Self { schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 16") }
    }
}
