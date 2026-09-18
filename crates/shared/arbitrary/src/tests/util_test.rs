// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/UtilTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 34
pub struct UtilTest {

}

impl UtilTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn int_as_int_range(&self) { todo!("translate CallExpression at Kotlin line 37") }

    pub fn int_as_long_range(&self) { todo!("translate CallExpression at Kotlin line 51") }

    pub fn long_as_long_range(&self) { todo!("translate CallExpression at Kotlin line 65") }

    pub fn arb_set_subset(&self) { todo!("translate CallExpression at Kotlin line 79") }

    pub fn arb_set_subset_with_range(&self) { todo!("translate CallExpression at Kotlin line 90") }

    pub fn set_arb_subset(&self) { todo!("translate CallExpression at Kotlin line 114") }

    pub fn filter_not_null(&self) { todo!("translate CallExpression at Kotlin line 134") }

    pub fn zip(&self) { todo!("translate CallExpression at Kotlin line 145") }

    pub fn weighted_choose_with_fallback(&self) { todo!("translate CallExpression at Kotlin line 160") }

    pub fn weighted_choose_list(&self) { todo!("translate CallExpression at Kotlin line 176") }

    pub fn weighted_choose_empty_list_empty(&self) {
        todo!("translate CallExpression at Kotlin line 192");
        todo!("translate CallExpression at Kotlin line 195");
    }

    pub fn weighted_choose_singleton_list(&self) {
        let arb = Arb::unit();
        assert_eq!(arb, Arb::weighted_choose(vec![todo!("translate BinaryExpression at Kotlin line 203")]));
    }

    pub fn arb_unit(&self) { todo!("translate CallExpression at Kotlin line 207") }

    pub fn collect(&self) { todo!("translate CallExpression at Kotlin line 211") }

    pub fn random_source_sample_weight(&self) { todo!("translate CallExpression at Kotlin line 221") }

    pub fn random_source_count(&self) { todo!("translate CallExpression at Kotlin line 233") }

    pub fn maybe_delay(&self) { todo!("translate CallExpression at Kotlin line 245") }
}
