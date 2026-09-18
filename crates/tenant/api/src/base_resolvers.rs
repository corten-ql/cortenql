// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/BaseResolvers.kt
use std::collections::{HashMap, HashSet};
use crate::field_value::FieldValue;
use crate::base_field_execution_context::BaseFieldExecutionContext;
use crate::node_execution_context::NodeExecutionContext;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 8
pub trait BaseUnbatchedFieldResolver {
    async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny>;
}

// Kotlin line 13
pub trait BaseBatchedFieldResolver {
    async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> Option<KotlinAny>;
}

// Kotlin line 18
pub trait BaseUnbatchedNodeResolver {
    async fn invoke_node_resolver(&self, context: NodeExecutionContext<KotlinAny>) -> Option<KotlinAny>;
}

// Kotlin line 23
pub trait BaseBatchedNodeResolver {
    async fn invoke_node_batch_resolver(&self, contexts: Vec<NodeExecutionContext<KotlinAny>>) -> HashMap<NodeExecutionContext<KotlinAny>, FieldValue<KotlinAny>>;
}
