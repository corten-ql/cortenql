// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/FakeGRTTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_shared_errors::exceptions::TenantUsageException;

// Kotlin line 13
pub struct FakeObjectTest {

}

impl FakeObjectTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk(&self, sdl: String, values: (String, Option<KotlinAny>), type_: String) -> FakeObject { MockSchema::mk(sdl)::todo!("translate CallExpression at Kotlin line 20") }

    pub fn get(&self) { kotlinx.coroutines.todo!("translate CallExpression at Kotlin line 29") }
}

// Kotlin line 58
pub struct FakeArgumentsTest {

}

impl FakeArgumentsTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk(&self, pairs: (String, Option<KotlinAny>)) -> FakeArguments { FakeArguments::new(pairs.to_map()) }

    pub fn get_and_try_get(&self) {
        mk().todo!("translate CallExpression at Kotlin line 64");
        mk(todo!("translate BinaryExpression at Kotlin line 70")).todo!("translate CallExpression at Kotlin line 70");
        mk(todo!("translate BinaryExpression at Kotlin line 76")).todo!("translate CallExpression at Kotlin line 76");
    }
}
