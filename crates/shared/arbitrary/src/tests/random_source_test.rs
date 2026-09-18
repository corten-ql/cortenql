// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/RandomSourceTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct RandomSourceTest {

}

impl RandomSourceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn sample_weight_endpoints_consume_no_randomness(&self) {
        let source = RandomSource::seeded(42i64);
        todo!("translate CallExpression at Kotlin line 15");
        assert_eq!(RandomSource::seeded(42i64)::random::next_long(), source.random.next_long());
    }

    pub fn sample_weight_includes_the_boundary(&self) {
        let source = RandomSource::new(todo!("translate ObjectLiteralExpression at Kotlin line 25"), 0i64);
        assert!(source.sample_weight(0.5));
        assert_false(source.sample_weight(0.4));
    }

    pub fn fork_produces_a_reproducible_independent_child_and_advances_its_parent_once(&self) {
        let parent = RandomSource::seeded(42i64);
        let replay_parent = RandomSource::seeded(42i64);
        let expected_parent = RandomSource::seeded(42i64);
        let child = parent.fork();
        let replay_child = replay_parent.fork();
        assert_not_same(parent, child);
        assert_eq!(expected_parent.random.next_long(), child.seed);
        todo!("translate CallExpression at Kotlin line 48");
        todo!("translate CallExpression at Kotlin line 51");
        let next = parent.random.next_long();
        assert_eq!(replay_parent.random.next_long(), next);
        assert_eq!(expected_parent.random.next_long(), next);
    }
}
