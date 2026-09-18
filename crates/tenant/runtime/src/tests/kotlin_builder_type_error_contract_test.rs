// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/buildertypeerror/KotlinBuilderTypeErrorContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 8
pub struct KotlinBuilderTypeErrorContractTest {

}

impl KotlinBuilderTypeErrorContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinBuilderTypeErrorContractTest_Query_ContainerResolver {

}

impl KotlinBuilderTypeErrorContractTest_Query_ContainerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Container {
        let item = Item::Builder::new(ctx)::name("wrong-type".to_owned())::build();
        let wrong_typed_list = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 17");
        return Container::Builder::new(ctx)::tags(wrong_typed_list)::build();
    }
}
