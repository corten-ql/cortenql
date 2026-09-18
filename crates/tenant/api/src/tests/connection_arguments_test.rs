// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/types/ConnectionArgumentsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 12
pub struct ConnectionArgumentsTest {

}

impl ConnectionArgumentsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn forward_to_offset_limit_with_no_args_uses_defaults(&self) {
        let args = TestForwardArgs::new();
        let result = args.to_offset_limit();
        assert_eq!(0, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn forward_to_offset_limit_with_first_uses_first_as_limit(&self) {
        let args = TestForwardArgs::new(10);
        let result = args.to_offset_limit();
        assert_eq!(0, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn forward_to_offset_limit_with_after_cursor_calculates_offset(&self) {
        let cursor = OffsetCursor::from_offset(5);
        let args = TestForwardArgs::new(cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(6, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn forward_to_offset_limit_with_first_and_after(&self) {
        let cursor = OffsetCursor::from_offset(10);
        let args = TestForwardArgs::new(5, cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(11, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn forward_to_offset_limit_respects_custom_default_page_size(&self) {
        let args = TestForwardArgs::new();
        let result = args.to_offset_limit(100);
        assert_eq!(0, result.offset);
        assert_eq!(100, result.limit);
    }

    pub fn forward_validate_passes_with_valid_args(&self) {
        let cursor = OffsetCursor::from_offset(5);
        let args = TestForwardArgs::new(10, cursor.value);
        args.validate();
    }

    pub fn forward_validate_throws_on_zero_first(&self) {
        let args = TestForwardArgs::new(0);
        let exception = todo!("translate CallExpression at Kotlin line 87");
        assert_eq!("first must be positive, got: 0".to_owned(), exception.message);
    }

    pub fn forward_validate_throws_on_negative_first(&self) {
        let args = TestForwardArgs::new(-5);
        let exception = todo!("translate CallExpression at Kotlin line 96");
        assert_eq!("first must be positive, got: -5".to_owned(), exception.message);
    }

    pub fn forward_validate_throws_on_invalid_after_cursor(&self) {
        let args = TestForwardArgs::new("invalid-cursor".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 105");
        assert_eq!("Invalid after cursor: invalid-cursor".to_owned(), exception.message);
    }

    pub fn forward_to_offset_limit_throws_on_invalid_args(&self) {
        let args = TestForwardArgs::new(-1);
        todo!("translate CallExpression at Kotlin line 114");
    }

    pub fn forward_requires_total_count_for_offset_limit_always_returns_false(&self) {
        assert_false(TestForwardArgs::new()::requires_total_count_for_offset_limit());
        assert_false(TestForwardArgs::new(10)::requires_total_count_for_offset_limit());
        assert_false(TestForwardArgs::new(OffsetCursor::from_offset(5)::value)::requires_total_count_for_offset_limit());
        assert_false(TestForwardArgs::new(10, OffsetCursor::from_offset(5)::value)::requires_total_count_for_offset_limit());
    }

    pub fn forward_to_offset_limit_with_total_count_delegates_to_single_arg_version(&self) {
        let cursor = OffsetCursor::from_offset(10);
        let args = TestForwardArgs::new(5, cursor.value);
        let result = args.to_offset_limit(100);
        assert_eq!(11, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn forward_to_offset_limit_with_negative_total_count_throws(&self) {
        let args = TestForwardArgs::new(5);
        let exception = todo!("translate CallExpression at Kotlin line 139");
        assert_eq!("totalCount must be non-negative, got: -1".to_owned(), exception.message);
    }

    pub fn backward_to_offset_limit_with_no_args_uses_defaults_and_sets_from_end(&self) {
        let args = TestBackwardArgs::new();
        let result = args.to_offset_limit();
        assert_eq!(-20, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn backward_to_offset_limit_with_last_uses_last_as_limit_and_sets_from_end(&self) {
        let args = TestBackwardArgs::new(10);
        let result = args.to_offset_limit();
        assert_eq!(-10, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn backward_to_offset_limit_with_before_cursor_calculates_offset(&self) {
        let cursor = OffsetCursor::from_offset(50);
        let args = TestBackwardArgs::new(cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(30, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn backward_to_offset_limit_with_last_and_before(&self) {
        let cursor = OffsetCursor::from_offset(20);
        let args = TestBackwardArgs::new(5, cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(15, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn backward_to_offset_limit_clamps_offset_to_zero_and_adjusts_limit(&self) {
        let cursor = OffsetCursor::from_offset(3);
        let args = TestBackwardArgs::new(10, cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(0, result.offset);
        assert_eq!(3, result.limit);
    }

    pub fn backward_to_offset_limit_respects_custom_default_page_size(&self) {
        let cursor = OffsetCursor::from_offset(100);
        let args = TestBackwardArgs::new(cursor.value);
        let result = args.to_offset_limit(50);
        assert_eq!(50, result.offset);
        assert_eq!(50, result.limit);
    }

    pub fn backward_validate_passes_with_valid_args(&self) {
        let cursor = OffsetCursor::from_offset(50);
        let args = TestBackwardArgs::new(10, cursor.value);
        args.validate();
    }

    pub fn backward_validate_throws_on_zero_last(&self) {
        let args = TestBackwardArgs::new(0);
        let exception = todo!("translate CallExpression at Kotlin line 212");
        assert_eq!("last must be positive, got: 0".to_owned(), exception.message);
    }

    pub fn backward_validate_throws_on_negative_last(&self) {
        let args = TestBackwardArgs::new(-3);
        let exception = todo!("translate CallExpression at Kotlin line 221");
        assert_eq!("last must be positive, got: -3".to_owned(), exception.message);
    }

    pub fn backward_validate_throws_on_invalid_before_cursor(&self) {
        let args = TestBackwardArgs::new("bad-cursor".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 230");
        assert_eq!("Invalid before cursor: bad-cursor".to_owned(), exception.message);
    }

    pub fn backward_to_offset_limit_throws_on_invalid_args(&self) {
        let args = TestBackwardArgs::new(-1);
        todo!("translate CallExpression at Kotlin line 239");
    }

    pub fn backward_requires_total_count_for_offset_limit_returns_true_when_before_is_null(&self) {
        assert!(TestBackwardArgs::new()::requires_total_count_for_offset_limit());
        assert!(TestBackwardArgs::new(10)::requires_total_count_for_offset_limit());
    }

    pub fn backward_requires_total_count_for_offset_limit_returns_false_when_before_is_present(&self) {
        let cursor = OffsetCursor::from_offset(50);
        assert_false(TestBackwardArgs::new(cursor.value)::requires_total_count_for_offset_limit());
        assert_false(TestBackwardArgs::new(10, cursor.value)::requires_total_count_for_offset_limit());
    }

    pub fn backward_to_offset_limit_with_total_count_computes_correct_offset(&self) {
        let args = TestBackwardArgs::new(10);
        let result = args.to_offset_limit(100);
        assert_eq!(90, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn backward_to_offset_limit_with_total_count_uses_default_page_size(&self) {
        let args = TestBackwardArgs::new();
        let result = args.to_offset_limit(100);
        assert_eq!(80, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn backward_to_offset_limit_with_total_count_clamps_offset_to_zero(&self) {
        let args = TestBackwardArgs::new(10);
        let result = args.to_offset_limit(5);
        assert_eq!(0, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn backward_to_offset_limit_with_total_count_and_before_cursor_ignores_total_count(&self) {
        let cursor = OffsetCursor::from_offset(50);
        let args = TestBackwardArgs::new(10, cursor.value);
        let result = args.to_offset_limit(1000);
        assert_eq!(40, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn backward_to_offset_limit_with_total_count_respects_custom_default_page_size(&self) {
        let args = TestBackwardArgs::new();
        let result = args.to_offset_limit(100, 30);
        assert_eq!(70, result.offset);
        assert_eq!(30, result.limit);
    }

    pub fn backward_to_offset_limit_with_negative_total_count_throws(&self) {
        let args = TestBackwardArgs::new(10);
        let exception = todo!("translate CallExpression at Kotlin line 301");
        assert_eq!("totalCount must be non-negative, got: -1".to_owned(), exception.message);
    }

    pub fn multidirectional_to_offset_limit_with_no_args_uses_defaults(&self) {
        let args = TestMultidirectionalArgs::new();
        let result = args.to_offset_limit();
        assert_eq!(0, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_forward_args_uses_forward_pagination(&self) {
        let cursor = OffsetCursor::from_offset(10);
        let args = TestMultidirectionalArgs::new(5, cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(11, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_only_first_uses_forward_pagination(&self) {
        let args = TestMultidirectionalArgs::new(15);
        let result = args.to_offset_limit();
        assert_eq!(0, result.offset);
        assert_eq!(15, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_only_after_uses_forward_pagination(&self) {
        let cursor = OffsetCursor::from_offset(5);
        let args = TestMultidirectionalArgs::new(cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(6, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_backward_args_uses_backward_pagination(&self) {
        let cursor = OffsetCursor::from_offset(30);
        let args = TestMultidirectionalArgs::new(10, cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(20, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_only_last_uses_backward_pagination(&self) {
        let args = TestMultidirectionalArgs::new(8);
        let result = args.to_offset_limit();
        assert_eq!(-8, result.offset);
        assert_eq!(8, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_only_before_uses_backward_pagination(&self) {
        let cursor = OffsetCursor::from_offset(40);
        let args = TestMultidirectionalArgs::new(cursor.value);
        let result = args.to_offset_limit();
        assert_eq!(20, result.offset);
        assert_eq!(20, result.limit);
    }

    pub fn multidirectional_to_offset_limit_respects_custom_default_page_size(&self) {
        let args = TestMultidirectionalArgs::new();
        let result = args.to_offset_limit(30);
        assert_eq!(0, result.offset);
        assert_eq!(30, result.limit);
    }

    pub fn multidirectional_validate_passes_with_forward_args_only(&self) {
        let cursor = OffsetCursor::from_offset(5);
        let args = TestMultidirectionalArgs::new(10, cursor.value);
        args.validate();
    }

    pub fn multidirectional_validate_passes_with_backward_args_only(&self) {
        let cursor = OffsetCursor::from_offset(50);
        let args = TestMultidirectionalArgs::new(10, cursor.value);
        args.validate();
    }

    pub fn multidirectional_validate_passes_with_no_args(&self) {
        let args = TestMultidirectionalArgs::new();
        args.validate();
    }

    pub fn multidirectional_validate_throws_when_mixing_first_and_last(&self) {
        let args = TestMultidirectionalArgs::new(10, 5);
        let exception = todo!("translate CallExpression at Kotlin line 402");
        assert_eq!("Cannot mix forward (first/after) and backward (last/before) pagination".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_when_mixing_first_and_before(&self) {
        let cursor = OffsetCursor::from_offset(20);
        let args = TestMultidirectionalArgs::new(10, cursor.value);
        let exception = todo!("translate CallExpression at Kotlin line 412");
        assert_eq!("Cannot mix forward (first/after) and backward (last/before) pagination".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_when_mixing_after_and_last(&self) {
        let after_cursor = OffsetCursor::from_offset(5);
        let args = TestMultidirectionalArgs::new(after_cursor.value, 10);
        let exception = todo!("translate CallExpression at Kotlin line 422");
        assert_eq!("Cannot mix forward (first/after) and backward (last/before) pagination".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_when_mixing_after_and_before(&self) {
        let after_cursor = OffsetCursor::from_offset(5);
        let before_cursor = OffsetCursor::from_offset(20);
        let args = TestMultidirectionalArgs::new(after_cursor.value, before_cursor.value);
        let exception = todo!("translate CallExpression at Kotlin line 433");
        assert_eq!("Cannot mix forward (first/after) and backward (last/before) pagination".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_when_mixing_all_args(&self) {
        let after_cursor = OffsetCursor::from_offset(5);
        let before_cursor = OffsetCursor::from_offset(20);
        let args = TestMultidirectionalArgs::new(10, after_cursor.value, 5, before_cursor.value);
        let exception = todo!("translate CallExpression at Kotlin line 449");
        assert_eq!("Cannot mix forward (first/after) and backward (last/before) pagination".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_on_invalid_first(&self) {
        let args = TestMultidirectionalArgs::new(-1);
        let exception = todo!("translate CallExpression at Kotlin line 458");
        assert_eq!("first must be positive, got: -1".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_on_invalid_last(&self) {
        let args = TestMultidirectionalArgs::new(0);
        let exception = todo!("translate CallExpression at Kotlin line 467");
        assert_eq!("last must be positive, got: 0".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_on_invalid_after_cursor(&self) {
        let args = TestMultidirectionalArgs::new("invalid".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 476");
        assert_eq!("Invalid after cursor: invalid".to_owned(), exception.message);
    }

    pub fn multidirectional_validate_throws_on_invalid_before_cursor(&self) {
        let args = TestMultidirectionalArgs::new("invalid".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 485");
        assert_eq!("Invalid before cursor: invalid".to_owned(), exception.message);
    }

    pub fn multidirectional_to_offset_limit_throws_on_mixed_args(&self) {
        let args = TestMultidirectionalArgs::new(10, 5);
        todo!("translate CallExpression at Kotlin line 494");
    }

    pub fn multidirectional_requires_total_count_for_offset_limit_returns_false_for_forward_args(&self) {
        assert_false(TestMultidirectionalArgs::new(10)::requires_total_count_for_offset_limit());
        assert_false(TestMultidirectionalArgs::new(OffsetCursor::from_offset(5)::value)::requires_total_count_for_offset_limit());
        assert_false(TestMultidirectionalArgs::new(10, OffsetCursor::from_offset(5)::value)::requires_total_count_for_offset_limit());
    }

    pub fn multidirectional_requires_total_count_for_offset_limit_returns_true_for_backward_without_before(&self) {
        assert!(TestMultidirectionalArgs::new(10)::requires_total_count_for_offset_limit());
    }

    pub fn multidirectional_requires_total_count_for_offset_limit_returns_false_for_backward_with_before(&self) {
        let cursor = OffsetCursor::from_offset(50);
        assert_false(TestMultidirectionalArgs::new(cursor.value)::requires_total_count_for_offset_limit());
        assert_false(TestMultidirectionalArgs::new(10, cursor.value)::requires_total_count_for_offset_limit());
    }

    pub fn multidirectional_requires_total_count_for_offset_limit_returns_false_for_no_args(&self) {
        assert_false(TestMultidirectionalArgs::new()::requires_total_count_for_offset_limit());
    }

    pub fn multidirectional_to_offset_limit_with_total_count_uses_forward_pagination(&self) {
        let cursor = OffsetCursor::from_offset(10);
        let args = TestMultidirectionalArgs::new(5, cursor.value);
        let result = args.to_offset_limit(100);
        assert_eq!(11, result.offset);
        assert_eq!(5, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_total_count_uses_backward_pagination_when_only_last(&self) {
        let args = TestMultidirectionalArgs::new(10);
        let result = args.to_offset_limit(100);
        assert_eq!(90, result.offset);
        assert_eq!(10, result.limit);
    }

    pub fn multidirectional_to_offset_limit_with_total_count_and_no_args_uses_defaults(&self) {
        let args = TestMultidirectionalArgs::new();
        let result = args.to_offset_limit(100);
        assert_eq!(0, result.offset);
        assert_eq!(20, result.limit);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionArgumentsTest_TestForwardArgs {
    pub first: Option<i32>,
    pub after: Option<String>,
}

impl ConnectionArgumentsTest_TestForwardArgs {
    pub fn new(first: Option<i32>, after: Option<String>) -> Self {
        Self { first, after }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionArgumentsTest_TestBackwardArgs {
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl ConnectionArgumentsTest_TestBackwardArgs {
    pub fn new(last: Option<i32>, before: Option<String>) -> Self {
        Self { last, before }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionArgumentsTest_TestMultidirectionalArgs {
    pub first: Option<i32>,
    pub after: Option<String>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl ConnectionArgumentsTest_TestMultidirectionalArgs {
    pub fn new(first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>) -> Self {
        Self { first, after, last, before }
    }
}
