// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/TenantApiInputValueNormalizer.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::grt::GRT;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_tenant_shared::input_value_normalizer_core::InputValueNormalizerCore;

// Kotlin line 10
pub struct TenantApiInputValueNormalizer {

}

impl TenantApiInputValueNormalizer {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn normalize_variables_for_engine(&self, variables: HashMap<String, Option<KotlinAny>>, global_id_codec: GlobalIDCodec) -> HashMap<String, Option<KotlinAny>> { InputValueNormalizerCore::normalize_variables_for_engine(variables, global_id_codec, KotlinInputValueAdapter) }

    pub fn normalize_value_for_engine(&self, value: Option<KotlinAny>, global_id_codec: GlobalIDCodec) -> Option<KotlinAny> { InputValueNormalizerCore::normalize_value_for_engine(value, global_id_codec, KotlinInputValueAdapter) }
}

// Kotlin line 36
pub struct KotlinInputValueAdapter {
    pub recurse_into_input_data: bool,
}

impl KotlinInputValueAdapter {
    pub fn new() -> Self {
        Self { recurse_into_input_data: false }
    }

    pub fn global_id_parts_or_null(&self, value: Option<KotlinAny>) -> Option<(String, String)> { todo!("translate SafeQualifiedExpression at Kotlin line 37") }

    pub fn input_data_or_null(&self, value: Option<KotlinAny>) -> Option<HashMap<String, Option<KotlinAny>>> { todo!("translate SafeQualifiedExpression at Kotlin line 41") }

    pub fn unsupported_grt_message_or_null(&self, value: Option<KotlinAny>) -> Option<String> { if todo!("translate IsExpression at Kotlin line 46") {
        todo!("translate StringTemplateExpression at Kotlin line 47") + "Only input GRTs, enum GRTs, GlobalID values, maps, lists, arrays, and scalars are supported.".to_owned();
    } else {
        None;
    } }
}
