// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/executioncontext/ExecutionContextTestSchema.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 10
pub trait ExecutionContextTestSchema {
    fn schema(&self) -> EngineSchema;
    fn sdl(&self) -> String { todo!("translate SuperExpression at Kotlin line 40").sdl() }
}
