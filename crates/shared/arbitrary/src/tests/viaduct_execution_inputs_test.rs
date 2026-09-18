// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ViaductExecutionInputsTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::arb_ext::as_sequence;
use vd_shared_graphql::graph_ql_oss_extensions::all_children_of_type;

// Kotlin line 18
pub struct ViaductExecutionInputsTest {

}

impl ViaductExecutionInputsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generates_valid_viaduct_execution_inputs(&self) { todo!("translate CallExpression at Kotlin line 21") }

    pub fn includes_operation_name(&self) { todo!("translate CallExpression at Kotlin line 39") }

    pub fn includes_variables(&self) { todo!("translate CallExpression at Kotlin line 51") }

    pub fn excludes_parent_fields_from_client_operations(&self) { todo!("translate CallExpression at Kotlin line 65") }
}
