// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/DeepArbSuiteTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct DeepArbSuiteTest {
    pub comparator: Comparator<i32>,
    pub checked_arb: CheckedArb<i32>,
}

impl DeepArbSuiteTest {
    pub fn new() -> Self {
        Self { comparator: Comparator::natural_order(), checked_arb: Arb::constant(1)::todo!("translate CallExpression at Kotlin line 15") }
    }

    pub fn check_all_uses_configured_seed_and_checks_each_sample_once(&self) {
        let mut observed_seed: Option<i64> = None;
        let mut check_count = 0;
        let recording_arb = todo!("translate ObjectLiteralExpression at Kotlin line 23");
        let suite = todo!("translate ObjectLiteralExpression at Kotlin line 31");
        suite.check_all();
        assert_eq!(123i64, observed_seed);
        assert_eq!(1, check_count);
    }
}
