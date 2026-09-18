// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/FeatureAppTestContractBaseTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::abstract_feature_app_test_contract_base::AbstractFeatureAppTestContractBase;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::tenant_module_injector_factory::NaiveTenantModuleInjectorFactory;

// Kotlin line 12
pub struct FeatureAppTestContractBaseTest {

}

impl FeatureAppTestContractBaseTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ordinary_build_exceptions_are_wrapped_with_the_original_cause(&self) {
        let failure = IllegalStateException::new("could not read flags".to_owned());
        let fixture = Fixture::new();
        fixture.init_viaduct_builder();
        fixture.todo!("translate CallExpression at Kotlin line 18");
        let thrown = todo!("translate CallExpression at Kotlin line 24");
        assert_same(failure, thrown.cause);
    }

    pub fn build_errors_escape_unchanged(&self) {
        let failure = LinkageError::new("could not load flag implementation".to_owned());
        let fixture = Fixture::new();
        fixture.init_viaduct_builder();
        fixture.todo!("translate CallExpression at Kotlin line 34");
        let thrown = todo!("translate CallExpression at Kotlin line 40");
        assert_same(failure, thrown);
    }

    pub fn a_failed_build_can_be_retried_and_the_successful_service_is_reused(&self) {
        let fixture = Fixture::new();
        fixture.init_viaduct_builder();
        fixture.todo!("translate CallExpression at Kotlin line 49");
        todo!("translate CallExpression at Kotlin line 54");
        fixture.todo!("translate CallExpression at Kotlin line 55");
        fixture.try_build_viaduct_service();
        let service = fixture.viaduct_service;
        fixture.todo!("translate CallExpression at Kotlin line 59");
        fixture.try_build_viaduct_service();
        assert_same(service, fixture.viaduct_service);
    }
}

pub struct FeatureAppTestContractBaseTest_Fixture {

}

impl FeatureAppTestContractBaseTest_Fixture {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn module_config_sources(&self) -> Inferred { vec![] }

    pub fn tenant_module_injector_factory(&self) -> Inferred { NaiveTenantModuleInjectorFactory }
}
