// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/GRTConvFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 10
pub trait GRTConvFactory {
    fn create(&self, internal_ctx: InternalContext, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, key_mapping: Option<KeyMapping>) -> Conv<Option<KotlinAny>, Value>;
    fn create_for_input_field(&self, internal_ctx: InternalContext, field: GraphQLInputObjectField) -> Conv<Option<KotlinAny>, Value>;
}

pub struct GRTConvFactory_Companion {

}

impl GRTConvFactory_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn const_(&self, conv: Conv<Option<KotlinAny>, Value>) -> GRTConvFactory { todo!("translate ObjectLiteralExpression at Kotlin line 28") }
}
