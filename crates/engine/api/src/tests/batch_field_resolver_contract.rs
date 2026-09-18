// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/BatchFieldResolverContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 11
pub trait BatchFieldResolverContract {
    fn field_batch_resolver_returns_value(&self) {
        let bootstrapper = todo!("translate CallExpression at Kotlin line 28");
        bootstrapper.todo!("translate CallExpression at Kotlin line 53");
        bootstrapper.todo!("translate CallExpression at Kotlin line 57");
    }
    fn field_batch_resolver_batches_in_a_tick(&self) {
        todo!("translate CallExpression at Kotlin line 65").todo!("translate CallExpression at Kotlin line 88");
    }
    fn field_batch_resolver_throws(&self) {
        todo!("translate CallExpression at Kotlin line 96").todo!("translate CallExpression at Kotlin line 117");
    }
    fn field_batch_resolver_returns_partial_errors(&self) {
        todo!("translate CallExpression at Kotlin line 132").todo!("translate CallExpression at Kotlin line 161");
    }
}

pub struct BatchFieldResolverContract_Companion {
    pub schema_sdl: String,
}

impl BatchFieldResolverContract_Companion {
    pub fn new() -> Self {
        Self { schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent() }
    }
}
