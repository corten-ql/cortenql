// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ResolveOnceTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 18
pub struct ResolveOnceTest {

}

impl ResolveOnceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn resolve_runs_block_only_once(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 21") }

    pub fn await_suspends_until_resolution_completes(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 35") }

    pub fn exception_propagates_to_await_calls(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 47") }

    pub fn cancellation_propagates_to_await_calls(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 65") }

    pub fn resolve_and_await_return_null_when_block_returns_null(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 90") }

    pub fn concurrent_resolves_return_same_result(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 98") }
}
