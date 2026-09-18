// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ViaductNodeResolversTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::run_standard_viaduct_feature_test;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::query_node_executor_factory::QueryNodeExecutorFactory;

// Kotlin line 24
pub struct ViaductNodeResolversTest {

}

impl ViaductNodeResolversTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_query_with_global_id_resolves_automatically(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 72");
    }

    pub fn nodes_query_with_mulitiple_global_ids_resolves_automatically(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn node_query_with_global_id_returns_null_with_framework_provided_resolver_disabled(&self) {
        bootstrapper.todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn nodes_query_with_multiple_global_ids_errors_with_framework_provided_resolver_disabled(&self) {
        bootstrapper.todo!("translate CallExpression at Kotlin line 143");
    }

    pub fn errors_with_a_syntactically_invalid_global_id_string(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 167");
    }

    pub fn errors_with_a_syntactically_valid_global_id_that_does_not_exist(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 199");
    }

    pub fn errors_with_a_global_id_that_exists_but_is_not_an_object_type(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 226");
    }

    pub fn errors_with_a_global_id_that_is_an_object_type_but_does_not_extend_node_interface(&self, engine2_enabled: bool) {
        bootstrapper.to_engine_test_module().todo!("translate CallExpression at Kotlin line 257");
    }

    pub fn undefined_query_node_and_nodes_fields_with_query_node_resolvers_enabled_does_not_break_standard_viaduct_bootstrapping(&self, engine2_enabled: bool) {
        let schema_without_nodes = todo!("translate StringTemplateExpression at Kotlin line 285");
        todo!("translate CallExpression at Kotlin line 294").to_engine_test_module().todo!("translate CallExpression at Kotlin line 305");
    }
}

pub struct ViaductNodeResolversTest_Companion {
    schema: String,
    bootstrapper: Inferred,
    internal_id_1: String,
    global_id_1: Inferred,
    internal_id_2: String,
    global_id_2: Inferred,
}

impl ViaductNodeResolversTest_Companion {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 27"), bootstrapper: todo!("translate CallExpression at Kotlin line 45"), internal_id_1: "123".to_owned(), global_id_1: get_global_id("User".to_owned(), self.internal_id_1), internal_id_2: "456".to_owned(), global_id_2: get_global_id("User".to_owned(), self.internal_id_2) }
    }

    fn get_global_id(&self, type_name: String, internal_id: String) -> String { GlobalIDCodecDefault::serialize(type_name, internal_id) }
}

pub struct ViaductNodeResolversTest_DirectNodeResolverTests {

}

impl ViaductNodeResolversTest_DirectNodeResolverTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn errors_with_a_non_string_global_id(&self) {
        let field_resolver = QueryNodeExecutorFactory::query_node_resolver;
        let mock_selector = FieldResolverExecutor::Selector::new(map_of(todo!("translate BinaryExpression at Kotlin line 327")), None, todo!("translate LambdaExpression at Kotlin line 329"), todo!("translate LambdaExpression at Kotlin line 330"));
        todo!("translate CallExpression at Kotlin line 333");
    }

    pub fn errors_with_a_non_list_ids_argument(&self) {
        let field_resolver = QueryNodeExecutorFactory::query_nodes_resolver;
        let mock_selector = FieldResolverExecutor::Selector::new(map_of(todo!("translate BinaryExpression at Kotlin line 346")), None, todo!("translate LambdaExpression at Kotlin line 348"), todo!("translate LambdaExpression at Kotlin line 349"));
        todo!("translate CallExpression at Kotlin line 352");
    }
}
