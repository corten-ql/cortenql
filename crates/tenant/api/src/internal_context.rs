// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/InternalContext.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::global_id::GlobalID;
use crate::node_object::NodeCompositeOutput;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_errors::exceptions::FrameworkException;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 11
pub trait InternalContext {
    fn schema(&self) -> EngineSchema;
    fn global_id_codec(&self) -> GlobalIDCodec;
    fn reflection_loader(&self) -> ReflectionLoader;
    fn grt_conv_factory(&self) -> GRTConvFactory;
    fn deserialize_global_id<T>(&self, serialized: String) -> GlobalID<T>;
}

// Kotlin line 50
pub fn internal() -> InternalContext { todo!("property initialization at Kotlin line 50") }
