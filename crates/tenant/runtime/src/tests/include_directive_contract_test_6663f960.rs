// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/includedirective/IncludeDirectiveContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct IncludeDirectiveContractTest {

}

impl IncludeDirectiveContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn using_include_directive_as_false(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 48").trim_indent()).todo!("translate CallExpression at Kotlin line 56");
    }

    pub fn using_include_directive_as_true(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 64").trim_indent()).todo!("translate CallExpression at Kotlin line 72");
    }

    pub fn using_include_directive_will_not_call_resolver_even_if_it_throws(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 85").trim_indent()).todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn using_include_as_a_given_parameter_from_another_resolver(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 109").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 122"))).todo!("translate CallExpression at Kotlin line 124");
    }
}
