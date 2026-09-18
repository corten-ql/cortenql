// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/CheckerResultTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct CheckerResultTest {

}

impl CheckerResultTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_checker_result_success(&self) {
        let result = CheckerResult::success;
        assert_null(result.as_error);
        assert_eq!(result, CheckerResult::success);
    }

    pub fn test_checker_result_error(&self) {
        let error = IllegalStateException::new("test".to_owned());
        let test_error_result = TestCheckerResultError::new(error);
        assert_eq!(error, test_error_result.error);
        assert_eq!(test_error_result, test_error_result.as_error);
        assert!(test_error_result.is_error_for_resolver(CheckerResultContext::new()));
    }

    pub fn test_checker_result_combine(&self) {
        let success_result = CheckerResult::success;
        let error_result = TestCheckerResultError::new(IllegalStateException::new("test error".to_owned()));
        assert_eq!(error_result, success_result.combine(error_result));
        assert_eq!(error_result, error_result.combine(success_result));
        let error_result1 = TestCheckerResultError::new(IllegalStateException::new("test error1".to_owned()));
        assert_eq!(error_result1, error_result.combine(error_result1));
        assert_eq!(error_result, error_result1.combine(error_result));
        let success_result1 = CheckerResult::success;
        assert_eq!(success_result, success_result.combine(success_result1));
        assert_eq!(success_result1, success_result1.combine(success_result));
    }
}

pub struct CheckerResultTest_TestCheckerResultError {
    pub error: KotlinError,
}

impl CheckerResultTest_TestCheckerResultError {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool {
        return true;
    }

    pub fn combine(&self, field_result: Error) -> Error {
        return field_result;
    }
}
