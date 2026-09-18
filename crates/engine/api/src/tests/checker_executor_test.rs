// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/CheckerExecutorTest.kt
use std::collections::{HashMap, HashSet};
use crate::checker_executor::CheckerExecutor;

// Kotlin line 7
pub struct CheckerExecutorTest {

}

impl CheckerExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_required_selection_set(&self) {
        let ce = CheckerExecutorTest::TestCheckerExecutor::new();
        assert_eq!(HashMap::new(), ce.required_selection_sets);
    }
}

pub struct CheckerExecutorTest_TestCheckerExecutor {

}

impl CheckerExecutorTest_TestCheckerExecutor {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult { CheckerResult::success }
}
