// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/ObjectBaseTestHelpersTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_shared_errors::exceptions::TenantUsageException;

// Kotlin line 16
pub struct ObjectBaseTestHelpersTest {
    gql_schema: Inferred,
    internal_context: Inferred,
    execution_context: Inferred,
}

impl ObjectBaseTestHelpersTest {
    pub fn new() -> Self {
        Self { gql_schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.gql_schema, "viaduct.api.testschema".to_owned()), execution_context: self.internal_context.execution_context }
    }

    pub fn internal_only_builder_put_with_alias(&self) { todo!("translate CallExpression at Kotlin line 24") }
}
