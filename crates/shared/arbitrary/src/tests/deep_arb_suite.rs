// Draft only. Source core/shared/arbitrary/src/testFixtures/kotlin/viaduct/arbitrary/common/DeepArbSuite.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct DeepArbSuite<T> {
    pub seed: i64,
    pub iterations: i32,
    min_violation_iterations: i32,
    seed_march_starting_seed: i64,
    pub checked_arb: CheckedArb<T>,
    pub comparator: Comparator<T>,
}

impl<T> DeepArbSuite<T> {
    pub fn new(seed: i64, iterations: i32, min_violation_iterations: i32, seed_march_starting_seed: i64) -> Self {
        Self { seed, iterations, min_violation_iterations, seed_march_starting_seed, checked_arb: todo!("derive property at Kotlin line 30"), comparator: todo!("derive property at Kotlin line 32") }
    }

    pub fn check_all(&self) {
        todo!("translate CallExpression at Kotlin line 42");
    }

    pub fn min_violation(&self) {
        todo!("translate SafeQualifiedExpression at Kotlin line 56");
    }

    pub fn seed_march(&self) {
        todo!("translate SafeQualifiedExpression at Kotlin line 69");
    }

    fn dump_and_fail(&self, violation: Violation<KotlinAny>) {
        let file = File::create_temp_file("violation-".to_owned(), ".txt".to_owned());
        FileWriter::new(file)::todo!("translate CallExpression at Kotlin line 75");
        fail(todo!("translate StringTemplateExpression at Kotlin line 79"));
    }
}
