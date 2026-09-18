// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/FieldDataLoaderContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 10
pub trait FieldDataLoaderContract {
    fn batch_field_resolution_clears_field_scope_to_prevent_cross_field_contamination(&self) {
        let mut fragments_in_batch_resolver: Option<HashMap<String, KotlinAny>> = None;
        let mut variables_in_batch_resolver: Option<HashMap<String, KotlinAny>> = None;
        todo!("translate CallExpression at Kotlin line 30").todo!("translate CallExpression at Kotlin line 62");
    }
}

pub struct FieldDataLoaderContract_Companion {
    schema_sdl: String,
}

impl FieldDataLoaderContract_Companion {
    pub fn new() -> Self {
        Self { schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 13").trim_indent() }
    }
}
