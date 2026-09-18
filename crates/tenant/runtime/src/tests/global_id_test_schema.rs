// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/globalid/GlobalIdTestSchema.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 10
pub struct GlobalIdTestSchema {
    pub schema: EngineSchema,
}

impl GlobalIdTestSchema {
    pub fn new() -> Self {
        Self { schema: todo!("derive property at Kotlin line 46") }
    }

    pub fn sdl(&self) -> String { todo!("translate SuperExpression at Kotlin line 44").sdl() }
}
