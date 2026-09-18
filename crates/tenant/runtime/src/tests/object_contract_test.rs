// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/objectresolver/ObjectContractTest.kt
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
        execute(todo!("translate StringTemplateExpression at Kotlin line 73").trim_indent()).todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn fragment_resolver_pattern(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 92").trim_indent()).todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn field_resolver_returns_a_list_of_foo_objects(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 111").trim_indent()).todo!("translate CallExpression at Kotlin line 121");
    }

    pub fn field_resolver_returns_a_list_of_nested_foo_objects(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 150").trim_indent()).todo!("translate CallExpression at Kotlin line 157");
    }

    pub fn field_resolver_with_arguments_returns_an_object_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 174").trim_indent()).todo!("translate CallExpression at Kotlin line 182");
    }

    pub fn field_resolver_with_null_arguments_returns_an_object_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent()).todo!("translate CallExpression at Kotlin line 203");
    }

    pub fn person_resolver_returns_object_type(&self) {
        execute(format!("query(\{}: String!) { personByName(name: \{}) { name age } }", name, name), map_of(todo!("translate BinaryExpression at Kotlin line 217"))).todo!("translate CallExpression at Kotlin line 218");
    }

    pub fn nested_object_types_are_accessible(&self) {
        execute(format!("query(\{}: String!) { personByName(name: \{}) { name address { street city country } } }", name, name), map_of(todo!("translate BinaryExpression at Kotlin line 232"))).todo!("translate CallExpression at Kotlin line 233");
    }

    pub fn object_field_resolver_computes_value(&self) {
        execute(format!("query(\{}: String!) { personByName(name: \{}) { name fullAddress } }", name, name), map_of(todo!("translate BinaryExpression at Kotlin line 251"))).todo!("translate CallExpression at Kotlin line 252");
    }

    pub fn nullable_fields_handled_correctly(&self) {
        execute("{ personByName(name: \"Dave\") { name age address { country } } }".to_owned()).todo!("translate CallExpression at Kotlin line 266");
    }
}
