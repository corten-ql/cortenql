// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/QueryPlanExecutionConditionTest.kt
use std::collections::{HashMap, HashSet};
use crate::query_plan_execution_condition::QueryPlanExecutionCondition;

// Kotlin line 11
pub struct QueryPlanExecutionConditionTest {

}

impl QueryPlanExecutionConditionTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct QueryPlanExecutionConditionTest_AlwaysExecuteTest {

}

impl QueryPlanExecutionConditionTest_AlwaysExecuteTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_execute_with_env_returns_true(&self) {
        let env = mockk(true);
        let result = QueryPlanExecutionCondition::always_execute::should_execute(env);
        assert!(result);
    }

    pub fn should_execute_with_null_env_returns_true(&self) {
        let result = QueryPlanExecutionCondition::always_execute::should_execute(None);
        assert!(result);
    }
}

pub struct QueryPlanExecutionConditionTest_SamInterfaceTest {

}

impl QueryPlanExecutionConditionTest_SamInterfaceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn sam_interface_works_correctly_with_env(&self) {
        let condition_returns_true = todo!("translate CallExpression at Kotlin line 35");
        let condition_returns_false = todo!("translate CallExpression at Kotlin line 36");
        let env = mockk(true);
        assert!(condition_returns_true.should_execute(env));
        assert_false(condition_returns_false.should_execute(env));
    }

    pub fn sam_interface_works_correctly_with_null_env(&self) {
        let condition_returns_true = todo!("translate CallExpression at Kotlin line 45");
        let condition_returns_false = todo!("translate CallExpression at Kotlin line 46");
        assert!(condition_returns_true.should_execute(None));
        assert_false(condition_returns_false.should_execute(None));
    }

    pub fn sam_interface_receives_env_parameter(&self) {
        let env = mockk(true);
        let mut received_env: Option<DataFetchingEnvironment> = None;
        let condition = todo!("translate CallExpression at Kotlin line 56");
        condition.should_execute(env);
        assert!(todo!("translate BinaryExpression at Kotlin line 63"), "SAM should receive the env parameter".to_owned());
    }
}
