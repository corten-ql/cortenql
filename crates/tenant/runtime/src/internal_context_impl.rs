// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/internal/InternalContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::grt_conv_factory::GRTConvFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeCompositeOutput;
use vd_tenant_api::node_object::NodeObject;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 15
pub struct InternalContextImpl {
    pub schema: EngineSchema,
    pub global_id_codec: ServiceGlobalIDCodec,
    pub reflection_loader: ReflectionLoader,
    pub grt_conv_factory: GRTConvFactory,
}

impl InternalContextImpl {
    pub fn new(schema: EngineSchema, global_id_codec: ServiceGlobalIDCodec, reflection_loader: ReflectionLoader, grt_conv_factory: GRTConvFactory) -> Self {
        Self { schema, global_id_codec, reflection_loader, grt_conv_factory }
    }

    pub fn deserialize_global_id<T>(&self, serialized: String) -> GlobalID<T> {
        todo!("translate DestructuringDeclaration at Kotlin line 22");
        let type_ = self.reflection_loader.reflection_for(type_name).todo!("translate CallExpression at Kotlin line 28");
        return GlobalID::new(type_, local_id);
    }
}
