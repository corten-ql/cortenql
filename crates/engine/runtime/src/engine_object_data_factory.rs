// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/EngineObjectDataFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 6
pub trait EngineObjectDataFactory {
    async fn create(&self, resolver_instrumentation_context: Option<ResolverInstrumentationContext>) -> Sync;
}
