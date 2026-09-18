// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLExecutionInputGenTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::checked_arb::with_check;

// Kotlin line 17
pub struct GraphQLExecutionInputGenTest {
    schema: String,
}

impl GraphQLExecutionInputGenTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 19").as_viaduct_schema }
    }

    fn mk_config(&self, anonymous_operation_weight: f64, operation_count: i32, implicit_null_value_weight: f64) -> Config { Config::default + (todo!("translate BinaryExpression at Kotlin line 38")) + (todo!("translate BinaryExpression at Kotlin line 39")) + (todo!("translate BinaryExpression at Kotlin line 40")) }

    pub fn anonymous_operation_weight(&self) { todo!("translate CallExpression at Kotlin line 44") }

    pub fn implicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 69") }

    pub fn generates_valid_execution_inputs_with_a_default_config(&self) { todo!("translate CallExpression at Kotlin line 98") }

    fn assert_all_valid(&self) {
        let violation = todo!("translate CallExpression at Kotlin line 103").min_violation(ExecutionInputComparator, random_source, iterations);
        todo!("translate CallExpression at Kotlin line 109");
    }
}
