// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/CallRecorderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct CallRecorderTest {

}

impl CallRecorderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn records_a_successful_invocation(&self) { todo!("translate CallExpression at Kotlin line 20") }

    pub fn re_throws_exception_and_records_the_failure(&self) {
        let ex = RuntimeException::new("boom".to_owned());
        let recorder = todo!("translate CallExpression at Kotlin line 33");
        let thrown = todo!("translate CallExpression at Kotlin line 35");
        assert_eq!(ex, thrown);
        assert_eq!(1, recorder.log.len());
        assert_false(recorder.log[0].result.is_success);
        assert_eq!(ex, recorder.log[0].result.exception_or_null());
    }

    pub fn records_multiple_invocations_in_call_order(&self) { todo!("translate CallExpression at Kotlin line 45") }

    pub fn log_returns_a_stable_snapshot(&self) { todo!("translate CallExpression at Kotlin line 58") }

    pub fn records_elapsed_time(&self) { todo!("translate CallExpression at Kotlin line 71") }

    pub fn entry_to_string_contains_arg_result_and_time(&self) { todo!("translate CallExpression at Kotlin line 82") }
}

pub struct CallRecorderTest_SingleEntryTests {

}

impl CallRecorderTest_SingleEntryTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returns_the_entry_when_exactly_one_invocation_was_recorded(&self) { todo!("translate CallExpression at Kotlin line 96") }

    pub fn throws_with_count_and_entry_details_when_log_is_not_exactly_1(&self) { todo!("translate CallExpression at Kotlin line 107") }
}

pub struct CallRecorderTest_SyncCallRecorderTests {

}

impl CallRecorderTest_SyncCallRecorderTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn records_a_successful_invocation(&self) {
        let recorder = CallRecorder::todo!("translate CallExpression at Kotlin line 126");
        recorder(42);
        assert_eq!(1, recorder.log.len());
        assert_eq!(42, recorder.log[0].arg);
        assert!(recorder.log[0].result.is_success);
        assert_eq!("42".to_owned(), recorder.log[0].result.get_or_throw());
    }

    pub fn re_throws_exception_and_records_the_failure(&self) {
        let ex = RuntimeException::new("boom".to_owned());
        let recorder = CallRecorder::todo!("translate CallExpression at Kotlin line 138");
        let thrown = todo!("translate CallExpression at Kotlin line 140");
        assert_eq!(ex, thrown);
        assert_eq!(1, recorder.log.len());
        assert_false(recorder.log[0].result.is_success);
        assert_eq!(ex, recorder.log[0].result.exception_or_null());
    }

    pub fn records_multiple_invocations_in_call_order(&self) {
        let recorder = CallRecorder::todo!("translate CallExpression at Kotlin line 150");
        recorder(1);
        recorder(2);
        recorder(3);
        assert_eq!(vec![1, 2, 3], recorder.log.todo!("translate CallExpression at Kotlin line 155"));
        assert_eq!(vec![2, 4, 6], recorder.log.todo!("translate CallExpression at Kotlin line 156"));
    }
}
