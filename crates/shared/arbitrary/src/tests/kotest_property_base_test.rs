// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/KotestPropertyBaseTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 20
pub struct KotestPropertyBaseTest {

}

impl KotestPropertyBaseTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn check_invariants_throws_assertion_error_on_failure(&self) {
        todo!("translate CallExpression at Kotlin line 25");
    }

    pub fn check_invariants_passes_on_success(&self) { todo!("translate CallExpression at Kotlin line 36") }

    pub fn configures_a_seed_from_ctor(&self) {
        let base = todo!("translate ObjectLiteralExpression at Kotlin line 44");
        assert_eq!(1i64, base.seed);
        assert_eq!(1i64, base.random_source.seed);
    }

    pub fn configures_a_random_seed_by_default(&self) {
        let base = todo!("translate ObjectLiteralExpression at Kotlin line 51");
        assert_eq!(base.seed, base.random_source.seed);
    }

    pub fn system_property_provides_the_default_seed_and_explicit_seeds_take_precedence(&self) {
        let previous = System::get_property(SEED_PROPERTY);
        todo!("translate TryExpression at Kotlin line 58");
    }

    pub fn random_source_is_seeded_deterministically(&self) {
        let a = todo!("translate ObjectLiteralExpression at Kotlin line 76");
        let b = todo!("translate ObjectLiteralExpression at Kotlin line 77");
        assert_eq!(Arb::int()::generate(a.random_source)::take(10)::todo!("translate CallExpression at Kotlin line 79")::to_list(), Arb::int()::generate(b.random_source)::take(10)::todo!("translate CallExpression at Kotlin line 80")::to_list());
    }

    pub fn for_all_uses_instance_seed_not_global_state(&self) { todo!("translate CallExpression at Kotlin line 86") }

    pub fn concurrent_instances_do_not_interfere_with_each_other(&self) { todo!("translate CallExpression at Kotlin line 122") }
}
