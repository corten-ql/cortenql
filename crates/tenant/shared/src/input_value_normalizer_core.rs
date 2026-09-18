// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/InputValueNormalizerCore.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 7
pub struct InputValueNormalizerCore {

}

impl InputValueNormalizerCore {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn normalize_variables_for_engine(&self, variables: HashMap<String, Option<KotlinAny>>, global_id_codec: GlobalIDCodec, adapter: InputValueAdapter) -> HashMap<String, Option<KotlinAny>> { variables.todo!("translate CallExpression at Kotlin line 63") }

    pub fn normalize_value_for_engine(&self, value: Option<KotlinAny>, global_id_codec: GlobalIDCodec, adapter: InputValueAdapter) -> Option<KotlinAny> {
        if value == None { return None };
        todo!("translate SafeQualifiedExpression at Kotlin line 77");
        todo!("translate SafeQualifiedExpression at Kotlin line 81");
        return todo!("translate WhenExpression at Kotlin line 89");
    }
}

pub trait InputValueNormalizerCore_InputValueAdapter {
    fn recurse_into_input_data(&self) -> bool;
    fn global_id_parts_or_null(&self, value: Option<KotlinAny>) -> Option<(String, String)>;
    fn input_data_or_null(&self, value: Option<KotlinAny>) -> Option<HashMap<String, Option<KotlinAny>>>;
    fn unsupported_grt_message_or_null(&self, value: Option<KotlinAny>) -> Option<String>;
}
