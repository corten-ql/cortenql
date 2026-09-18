// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/inludedirective/featurapps/IncludeDirectiveContractTest.kt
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
        execute(todo!("translate StringTemplateExpression at Kotlin line 30").trim_indent()).todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn using_include_directive_as_true(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent()).todo!("translate CallExpression at Kotlin line 54");
    }

    pub fn using_include_directive_will_not_call_resolver_even_if_it_throws(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 67").trim_indent()).todo!("translate CallExpression at Kotlin line 78");
    }

    pub fn using_include_as_a_given_parameter_from_another_resolver(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 91").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 104"))).todo!("translate CallExpression at Kotlin line 106");
    }
}
