// Draft only. Source core/shared/arbitrary/src/testFixtures/kotlin/viaduct/arbitrary/common/KotestPropertyBase.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 17
pub struct KotestPropertyBase {
    pub seed: i64,
    pub iterations: i32,
    pub random_source: RandomSource,
}

impl KotestPropertyBase {
    pub fn new(seed: i64, iterations: i32) -> Self {
        Self { seed, iterations, random_source: RandomSource::seeded(seed) }
    }

    fn config(&self, iterations: Option<i32>) -> PropTestConfig { PropTestConfig::new(self.seed, iterations) }

    pub async fn for_all<A>(&self, property: Inferred) -> Inferred { io.kotest.property.for_all(config(), self, property) }

    pub async fn for_all<A>(&self, iterations: i32, property: Inferred) -> Inferred { io.kotest.property.for_all(config(iterations), self, property) }

    pub async fn check_all<A>(&self, property: Inferred) -> Inferred { io.kotest.property.check_all(config(), self, property) }

    pub async fn check_all<A>(&self, iterations: i32, property: Inferred) -> Inferred { io.kotest.property.check_all(iterations, config(), self, property) }

    pub async fn for_none<A>(&self, property: Inferred) -> Inferred { io.kotest.property.for_none(config(), self, property) }

    pub async fn for_none<A>(&self, iterations: i32, property: Inferred) -> Inferred { io.kotest.property.for_none(config(iterations), self, property) }

    pub async fn check_invariants<T>(&self, iter: Option<i32>, fn_: Inferred) {
        let cfg = config(iter);
        todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn as_sequence<T>(&self) -> Vec<T> { generate(self.random_source).todo!("translate CallExpression at Kotlin line 110") }
}

pub struct KotestPropertyBase_Companion {
    pub seed_property: String,
}

impl KotestPropertyBase_Companion {
    pub fn new() -> Self {
        Self { seed_property: "viaduct.arbitrary.seed".to_owned() }
    }

    pub fn default_seed(&self) -> i64 { todo!("translate SafeQualifiedExpression at Kotlin line 115").unwrap_or_else(|| Random::next_long()) }
}
