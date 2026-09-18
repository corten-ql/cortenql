// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/FromFieldVariablesContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use crate::invalid_variable_exception::InvalidVariableException;
use crate::required_selection_set_graph::RequiredSelectionsCycleException;

// Kotlin line 7
pub struct FromFieldVariablesContractTest {

}

impl FromFieldVariablesContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invalid_variable_name(&self, error: KotlinError) -> String { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 8")).variable_name }

    pub fn is_required_selections_cycle(&self, error: KotlinError) -> bool { todo!("translate IsExpression at Kotlin line 10") }
}
