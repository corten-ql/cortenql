// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/variables/bootstrap/defaults/DefaultsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 8
pub struct DefaultsContractTest {

}

impl DefaultsContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn a_required_selection_can_provide_an_empty_input_object_that_will_have_its_defaults_filled_in(&self) {
        execute("{ outer1 }".to_owned()).todo!("translate CallExpression at Kotlin line 28");
    }

    pub fn a_required_selection_can_provide_a_null_object_that_will_not_have_its_defaults_filled_in(&self) {
        execute("{ outer2 }".to_owned()).todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn a_field_with_an_argument_with_an_inner_default_value_can_be_omitted_and_all_defaults_will_be_filled_in(&self) {
        execute("{ outer3 }".to_owned()).todo!("translate CallExpression at Kotlin line 48");
        execute("{ outer3(arg:{}) }".to_owned()).todo!("translate CallExpression at Kotlin line 55");
    }

    pub fn a_resolver_can_pass_an_empty_input_object_as_a_variable_and_all_defaults_will_be_filled_in(&self) {
        execute("{ outer4 }".to_owned()).todo!("translate CallExpression at Kotlin line 65");
        execute("{ outer4(arg:{}) }".to_owned()).todo!("translate CallExpression at Kotlin line 72");
    }
}
