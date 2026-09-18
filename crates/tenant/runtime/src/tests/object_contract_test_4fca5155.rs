// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/trivial/ObjectContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct ObjectContractTest {

}

impl ObjectContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn shorthand_resolver_pattern(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent()).todo!("translate CallExpression at Kotlin line 51");
    }

    pub fn fragment_resolver_pattern(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 63").trim_indent()).todo!("translate CallExpression at Kotlin line 70");
    }

    pub fn field_resolver_returns_a_list_of_foo_objects(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 82").trim_indent()).todo!("translate CallExpression at Kotlin line 92");
    }

    pub fn field_resolver_returns_a_list_of_nested_foo_objects(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 121").trim_indent()).todo!("translate CallExpression at Kotlin line 128");
    }

    pub fn field_resolver_with_arguments_returns_an_object_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 145").trim_indent()).todo!("translate CallExpression at Kotlin line 153");
    }

    pub fn field_resolver_with_null_arguments_returns_an_object_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 166").trim_indent()).todo!("translate CallExpression at Kotlin line 174");
    }
}
