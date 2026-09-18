// Draft only. Source core/service/wiring/src/test/kotlin/viaduct/service/BasicViaductFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::tenant_module_injector_factory::NaiveTenantModuleInjectorFactory;
use vd_service_runtime::schema_configuration::SchemaConfiguration;

// Kotlin line 12
pub struct BasicViaductFactoryTest {

}

impl BasicViaductFactoryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_should_attempt_to_build_viaduct_from_classpath_registry(&self) {
        let viaduct = BasicViaductFactory::create();
        let result = viaduct.execute_async(ExecutionInput::create("{ __typename greeting }".to_owned())).join();
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 18"), todo!("translate BinaryExpression at Kotlin line 18")), result.get_data());
    }
}

pub struct BasicViaductFactoryTest_SchemaScopeInfoTests {

}

impl BasicViaductFactoryTest_SchemaScopeInfoTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scoped_schema_should_expose_scoped_schema_id(&self) {
        let scope_info = SchemaScopeInfo::Scoped::new("test-schema".to_owned(), set_of("admin".to_owned(), "user".to_owned()));
        let scoped = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 27");
        assert_eq!("test-schema".to_owned(), scoped.id);
        assert_eq!(set_of("admin".to_owned(), "user".to_owned()), scoped.scope_ids);
    }

    pub fn base_schema_should_expose_canonical_base_schema_id(&self) {
        let scope_info = SchemaScopeInfo::base;
        assert_eq!(SchemaId::base, scope_info.schema_id);
    }

    pub fn should_reject_blank_id(&self) {
        todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn scoped_schema_should_reject_empty_scopes(&self) {
        todo!("translate CallExpression at Kotlin line 48");
    }

    pub fn to_scope_config_should_preserve_scoped_intent(&self) {
        let scope_info = SchemaScopeInfo::Scoped::new("public".to_owned(), set_of("scope1".to_owned(), "scope2".to_owned()));
        let scope_config = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 57");
        assert_eq!("public".to_owned(), scope_config.id);
        assert_eq!(set_of("scope1".to_owned(), "scope2".to_owned()), scope_config.scope_ids);
    }

    pub fn to_scope_config_should_preserve_base_intent(&self) {
        let scope_info = SchemaScopeInfo::base;
        let scope_config = scope_info.to_scope_config();
        assert_eq!(SchemaConfiguration::scope_config::base, scope_config);
    }
}

pub struct BasicViaductFactoryTest_CreateTests {

}

impl BasicViaductFactoryTest_CreateTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_should_accept_a_custom_tenant_module_injector_factory(&self) {
        let viaduct = BasicViaductFactory::create(NaiveTenantModuleInjectorFactory);
        let result = viaduct.execute_async(ExecutionInput::create("{ __typename }".to_owned())).join();
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 82")), result.get_data());
    }

    pub fn create_should_accept_scoped_schemas(&self) {
        todo!("translate CallExpression at Kotlin line 87");
    }

    pub fn create_should_accept_multiple_mixed_scopes(&self) {
        todo!("translate CallExpression at Kotlin line 98");
    }

    pub fn create_should_reject_empty_scoped_schemas_list(&self) {
        todo!("translate CallExpression at Kotlin line 111");
    }
}
