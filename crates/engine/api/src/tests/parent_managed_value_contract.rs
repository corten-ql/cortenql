// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ParentManagedValueContract.kt
use std::collections::{HashMap, HashSet};
use crate::parent_managed_value::ParentManagedValue;
use crate::tests::engine_test_module::EngineTestModule;

// Kotlin line 9
pub trait ParentManagedValueContract {
    fn resolver_takes_over_nested_selection(&self) {
        todo!("translate CallExpression at Kotlin line 45").todo!("translate CallExpression at Kotlin line 54");
    }
    fn policy_propagates_through_deep_nesting(&self) {
        todo!("translate CallExpression at Kotlin line 62").todo!("translate CallExpression at Kotlin line 84");
    }
    fn policy_propagates_to_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 121").todo!("translate CallExpression at Kotlin line 140");
    }
}

pub struct ParentManagedValueContract_Companion {
    sdl: String,
}

impl ParentManagedValueContract_Companion {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 12").trim_indent() }
    }
}
