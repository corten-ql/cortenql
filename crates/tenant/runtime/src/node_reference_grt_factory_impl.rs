// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/internal/NodeReferenceGRTFactoryImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::node_reference_grt_factory::NodeReferenceGRTFactory;
use vd_tenant_api::node_object::NodeObject;
use vd_engine_api::node_reference::NodeReference;
use crate::grt_constructor_extensions::to_object_grt;

// Kotlin line 11
pub trait NodeReferenceGRTFactoryImpl {
    fn node_reference_factory(&self) -> Box<dyn Fn(String, GraphQLObjectType) -> NodeReference>;
    fn node_ref<T>(&self, id: GlobalID<T>, internal_context: InternalContext) -> T {
        let type_ = internal_context.schema.schema.get_object_type(id.type_.name);
        let node_reference = node_reference_factory(internal_context.global_id_codec.serialize(id.type_.name, id.internal_id), type_);
        return node_reference.to_object_grt(internal_context, id.type_.kcls);
    }
}
