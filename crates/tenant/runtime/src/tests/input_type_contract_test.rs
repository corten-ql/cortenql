// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/inputtype/InputTypeContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 10
pub struct InputTypeContractTest {

}

impl InputTypeContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn resolver_receives_input_type(&self) {
        execute(format!("query(\{}: UserInput!) { userByName(input: \{}) { name age } }", input, input), map_of(todo!("translate BinaryExpression at Kotlin line 46"))).todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn input_type_with_nullable_field(&self) {
        execute(format!("query(\{}: UserInput!) { userByName(input: \{}) { name age } }", input, input), map_of(todo!("translate BinaryExpression at Kotlin line 61"))).todo!("translate CallExpression at Kotlin line 62");
    }

    pub fn inline_input_type(&self) {
        execute("{ userByName(input: { name: \"Charlie\", age: 25 }) { name age } }".to_owned()).todo!("translate CallExpression at Kotlin line 76");
    }

    pub fn arbitrary_precision_scalar_variables_round_trip(&self) {
        let balance = BigDecimal::new("12345678901234567890.12345678901234567890".to_owned());
        let serial = BigInteger::new("123456789012345678901234567890".to_owned());
        execute(todo!("translate StringTemplateExpression at Kotlin line 92").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 101"))).todo!("translate CallExpression at Kotlin line 107");
    }

    pub fn arbitrary_precision_scalar_literals_round_trip(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent()).todo!("translate CallExpression at Kotlin line 134");
    }
}
