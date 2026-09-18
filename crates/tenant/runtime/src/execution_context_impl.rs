// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/ExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeCompositeOutput;
use vd_tenant_api::node_object::NodeObject;
use vd_shared_errors::exceptions::handle_framework_errors;

// Kotlin line 11
pub struct ExecutionContextImpl {
    base_data: InternalContext,
    pub schema: Inferred,
    pub global_id_codec: Inferred,
    pub reflection_loader: Inferred,
    pub grt_conv_factory: Inferred,
}

impl ExecutionContextImpl {
    pub fn new(base_data: InternalContext) -> Self {
        Self { base_data, schema: base_data.schema, global_id_codec: base_data.global_id_codec, reflection_loader: base_data.reflection_loader, grt_conv_factory: base_data.grt_conv_factory }
    }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> Inferred { todo!("translate CallExpression at Kotlin line 49") }

    pub fn deserialize_global_id<T>(&self, serialized: String) -> GlobalID<T> { self.base_data.deserialize_global_id(serialized) }
}
