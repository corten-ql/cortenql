// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/internal/CachingGRTConvFactory.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::grt_conv_factory::GRTConvFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::key_mapping::KeyMapping;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 15
pub struct CachingGRTConvFactory {
    underlying: GRTConvFactory,
    pub create_cache_size: i64,
    pub create_for_input_field_cache_size: i64,
    type_cache: Inferred,
    field_cache: Inferred,
}

impl CachingGRTConvFactory {
    pub fn new(underlying: GRTConvFactory, create_cache_size: i64, create_for_input_field_cache_size: i64) -> Self {
        Self { underlying, create_cache_size, create_for_input_field_cache_size, type_cache: Caffeine::new_builder()::maximum_size(create_cache_size)::build(), field_cache: Caffeine::new_builder()::maximum_size(create_for_input_field_cache_size)::build() }
    }

    pub fn create(&self, internal_ctx: InternalContext, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, key_mapping: Option<KeyMapping>) -> Conv<Option<KotlinAny>, Value> {
        if selection_set == None {
            let type_name = todo!("translate SafeQualifiedExpression at Kotlin line 43");
            if type_name != None {
                return todo!("translate PostfixExpression at Kotlin line 45");
            };
        };
        return self.underlying.create(internal_ctx, type_, selection_set, key_mapping);
    }

    pub fn create_for_input_field(&self, internal_ctx: InternalContext, field: GraphQLInputObjectField) -> Conv<Option<KotlinAny>, Value> { todo!("translate PostfixExpression at Kotlin line 57") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CachingGRTConvFactory_TypeCacheKey {
    pub type_name: String,
    pub key_mapping: Option<KeyMapping>,
}

impl CachingGRTConvFactory_TypeCacheKey {
    pub fn new(type_name: String, key_mapping: Option<KeyMapping>) -> Self {
        Self { type_name, key_mapping }
    }
}
