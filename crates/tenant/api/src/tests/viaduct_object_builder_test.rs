// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/ViaductObjectBuilderTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::viaduct_object_builder::ViaductObjectBuilder;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_shared_errors::exceptions::TenantUsageException;

// Kotlin line 22
pub struct ViaductObjectBuilderTest {
    context: Inferred,
}

impl ViaductObjectBuilderTest {
    pub fn new() -> Self {
        Self { context: MockInternalContext::create(ApiTestSchema::schema, "viaduct.api.testschema".to_owned()) }
    }

    pub fn test_basic_build(&self) { todo!("translate CallExpression at Kotlin line 28") }

    pub fn test_put_viaduct_object_builder_as_value(&self) { todo!("translate CallExpression at Kotlin line 41") }

    pub fn test_list_type(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn test_bad_field_name(&self) { todo!("translate CallExpression at Kotlin line 98") }

    pub fn test_invalid_scalar_type(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn test_invalid_scalar_type_date_time(&self) { todo!("translate CallExpression at Kotlin line 120") }

    pub fn test_invalid_enum_type(&self) { todo!("translate CallExpression at Kotlin line 131") }

    pub fn test_invalid_list_type(&self) { todo!("translate CallExpression at Kotlin line 142") }

    pub fn test_invalid_object_type(&self) { todo!("translate CallExpression at Kotlin line 153") }

    pub fn test_non_null_type(&self) { todo!("translate CallExpression at Kotlin line 167") }

    pub fn test_id_type(&self) { todo!("translate CallExpression at Kotlin line 178") }
}
