// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ConformerTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 22
pub struct ConformerTest {

}

impl ConformerTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ctor_conformers_with_different_seeds_produce_different_results(&self) {
        todo!("translate CallExpression at Kotlin line 25");
    }

    pub fn ctor_conformers_with_the_same_seeds_produce_the_same_results(&self) {
        todo!("translate CallExpression at Kotlin line 42");
    }

    pub fn ctor_can_create_fixed_wiring(&self) {
        todo!("translate CallExpression at Kotlin line 59");
    }

    pub fn check_arb_based_wiring_can_succeed(&self) {
        todo!("translate CallExpression at Kotlin line 69");
    }

    pub fn check_fixed_wiring_can_succeed(&self) {
        todo!("translate CallExpression at Kotlin line 78");
    }

    pub fn check_check_no_modern_errors(&self) {
        todo!("translate CallExpression at Kotlin line 88");
    }

    pub fn check_check_results_equal(&self) {
        let int = AtomicInteger::new(0);
        todo!("translate CallExpression at Kotlin line 105");
    }

    pub fn check_extra_checks(&self) {
        todo!("translate CallExpression at Kotlin line 121");
    }

    pub fn check_all_succeeds(&self) {
        todo!("translate CallExpression at Kotlin line 139");
    }

    pub fn check_all_failure_includes_correct_seed_value(&self) {
        let conformer_seed = 42i64;
        let assertion_failure = todo!("translate CallExpression at Kotlin line 152");
        todo!("translate CallExpression at Kotlin line 161");
    }
}
