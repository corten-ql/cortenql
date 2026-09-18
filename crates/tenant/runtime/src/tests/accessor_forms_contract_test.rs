// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/accessorforms/AccessorFormsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 10
pub trait AccessorFormsContractTest {
    fn every_form_returns_null_for_a_selected_field_whose_value_is_null(&self) {
        execute("{ widget { nullReads } }".to_owned()).todo!("translate CallExpression at Kotlin line 79");
    }
    fn every_form_reads_an_aliased_selection(&self) {
        execute("{ widget { aliasedReads } }".to_owned()).todo!("translate CallExpression at Kotlin line 86");
    }
    fn strict_read_of_a_field_outside_the_fragment_fails(&self) {
        execute("{ widget { unselectedStrictRead } }".to_owned()).todo!("translate CallExpression at Kotlin line 93");
    }
    fn soft_read_of_a_field_outside_the_fragment_fails_as_well(&self) {
        execute("{ widget { unselectedSoftRead } }".to_owned()).todo!("translate CallExpression at Kotlin line 106");
    }
    fn unaliased_read_of_an_aliased_selection_fails(&self) {
        execute("{ widget { unaliasedRead } }".to_owned()).todo!("translate CallExpression at Kotlin line 119");
    }
    fn soft_read_of_a_field_the_builder_never_set_fails(&self) {
        execute("{ widget { builderUnsetRead } }".to_owned()).todo!("translate CallExpression at Kotlin line 132");
    }
    fn a_tenant_error_fails_only_its_own_field(&self) {
        let result = execute("{ widget { name brokenByError } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 147")), result.get_data());
        assert_eq!(vec![vec!["widget".to_owned(), "brokenByError".to_owned()]], result.errors.todo!("translate CallExpression at Kotlin line 148"));
    }
    fn the_soft_form_returns_null_only_for_data_side_failures(&self) {
        execute("{ widget { failureReads } }".to_owned()).todo!("translate CallExpression at Kotlin line 153");
    }
    fn invalid_value_classification_is_identical_across_every_accessor_form(&self) {
        execute("{ widget { invalidValueReads } }".to_owned()).todo!("translate CallExpression at Kotlin line 171");
    }
}
