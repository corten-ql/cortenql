// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/ArbExtTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;

// Kotlin line 25
pub struct ArbExtTest {

}

impl ArbExtTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn gen_as_sequence(&self) { todo!("translate CallExpression at Kotlin line 29") }

    pub fn arb_flatten(&self) { todo!("translate CallExpression at Kotlin line 43") }

    pub fn arb_flatten_edge_case_delegates_to_underlying(&self) {
        let arb = Arb::constant(vec![1, 2, 3])::flatten();
        let edge = arb.edgecase(RandomSource::seeded(0));
        assert!(edge != None && todo!("translate BinaryExpression at Kotlin line 69"));
    }

    pub fn arb_map_not_null(&self) { todo!("translate CallExpression at Kotlin line 74") }

    pub fn any_fail_property_failure_message_includes_seed_when_provided(&self) {
        todo!("translate CallExpression at Kotlin line 86").todo!("translate CallExpression at Kotlin line 88");
        let explicit_seed = UUID::random_uuid()::least_significant_bits;
        todo!("translate CallExpression at Kotlin line 95").todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn arb_flatten_items_within_a_chunk_are_consecutive(&self) {
        let arb = Arb::of(vec![1, 1], vec![2, 2])::flatten();
        let values = arb.as_sequence(random_source).take(4).to_list();
        assert_eq!(values[0], values[1]);
        assert_eq!(values[2], values[3]);
    }

    pub fn arb_flatten_skips_empty_chunks(&self) {
        let arb = Arb::of(vec![], vec!["a".to_owned()], vec![], vec!["b".to_owned()])::flatten();
        let values = arb.as_sequence(random_source).take(10).to_list();
        assert!(values.todo!("translate CallExpression at Kotlin line 116"));
    }

    pub fn map_not_null_drops_nulls(&self) {
        let arb = Arb::of(1, 2, 3, 4, 5)::todo!("translate CallExpression at Kotlin line 121");
        let values = arb.as_sequence(random_source).take(100).to_set();
        assert_eq!(set_of(2, 4), values);
    }
}
