// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/InputTypeFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_tenant_shared::input_type_factory::InputTypeFactory;

// Kotlin line 8
pub struct InputTypeFactory {

}

impl InputTypeFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn arguments_input_type(&self, name: String, type_name: String, field_name: String, schema: EngineSchema) -> GraphQLInputObjectType { SharedInputTypeFactory::arguments_input_type(name, type_name, field_name, schema) }

    pub fn input_object_input_type(&self, name: String, schema: EngineSchema) -> GraphQLInputObjectType { SharedInputTypeFactory::input_object_input_type(name, schema) }
}
