// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/ConnectionArgumentsSupportTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct ConnectionArgumentsSupportTest {
    support: Inferred,
}

impl ConnectionArgumentsSupportTest {
    pub fn new() -> Self {
        Self { support: ConnectionArgumentsSupport }
    }

    pub fn forward_with_first_and_no_after_starts_at_offset_zero(&self) {
        assert_eq!(OffsetBounds::new(0, 3), self.support.forward_offset_limit(3, None, 20));
    }

    pub fn forward_with_an_after_cursor_offsets_to_cursor_plus_one(&self) {
        let after = OffsetCursorCodec::encode(2);
        assert_eq!(OffsetBounds::new(3, 3), self.support.forward_offset_limit(3, after, 20));
    }

    pub fn forward_without_first_defaults_the_limit_to_the_default_page_size(&self) {
        assert_eq!(OffsetBounds::new(0, 20), self.support.forward_offset_limit(None, None, 20));
    }

    pub fn forward_validate_throws_when_first_is_not_positive(&self) {
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn forward_validate_throws_for_an_invalid_after_cursor(&self) {
        todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn forward_rejects_maximum_after_cursor_because_it_cannot_be_advanced(&self) {
        let after = OffsetCursorCodec::encode(Int::max_value);
        let exception = todo!("translate CallExpression at Kotlin line 50");
        assert_eq!(format!("after cursor cannot advance beyond Int.MAX_VALUE: {}", after), exception.message);
    }

    pub fn backward_without_before_requires_total_count(&self) {
        assert!(self.support.backward_requires_total_count(None));
        assert_false(self.support.backward_requires_total_count(OffsetCursorCodec::encode(7)));
    }

    pub fn backward_without_before_returns_the_negative_offset_tail_signal(&self) {
        assert_eq!(OffsetBounds::new(-3, 3), self.support.backward_offset_limit(3, None, 20));
    }

    pub fn backward_without_before_but_known_total_count_computes_offset_from_the_end(&self) {
        assert_eq!(OffsetBounds::new(7, 3), self.support.backward_offset_limit(3, None, 10, 20));
    }

    pub fn backward_with_a_before_cursor_clamps_offset_and_limit(&self) {
        let before = OffsetCursorCodec::encode(7);
        assert_eq!(OffsetBounds::new(4, 3), self.support.backward_offset_limit(3, before, 20));
    }

    pub fn backward_validate_throws_when_last_is_not_positive(&self) {
        todo!("translate CallExpression at Kotlin line 86");
    }

    pub fn backward_validate_throws_for_an_invalid_before_cursor(&self) {
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn multidirectional_with_forward_args_uses_forward_math(&self) {
        assert_eq!(OffsetBounds::new(0, 3), self.support.multidirectional_offset_limit(3, None, None, None, 20));
    }

    pub fn multidirectional_with_backward_args_only_uses_backward_math(&self) {
        let before = OffsetCursorCodec::encode(7);
        assert_eq!(OffsetBounds::new(4, 3), self.support.multidirectional_offset_limit(None, None, 3, before, 20));
    }

    pub fn multidirectional_with_no_args_returns_the_first_page_at_the_default_size(&self) {
        assert_eq!(OffsetBounds::new(0, 20), self.support.multidirectional_offset_limit(None, None, None, None, 20));
    }

    pub fn multidirectional_mixing_forward_and_backward_throws_from_to_offset_limit(&self) {
        todo!("translate CallExpression at Kotlin line 123");
    }

    pub fn multidirectional_mixing_forward_and_backward_throws_from_validate(&self) {
        todo!("translate CallExpression at Kotlin line 130");
    }

    pub fn multidirectional_requires_total_count_is_true_only_for_backward_without_before(&self) {
        assert_false(self.support.multidirectional_requires_total_count(3, None, None, None));
        assert!(self.support.multidirectional_requires_total_count(None, None, 3, None));
        assert_false(self.support.multidirectional_requires_total_count(None, None, 3, OffsetCursorCodec::encode(7)));
    }
}
