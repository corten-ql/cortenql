// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/submutations/KotlinRecursiveSubmutationContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 10
pub struct ExampleMutationSelectionsMutation {

}

impl ExampleMutationSelectionsMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 13
pub struct KotlinRecursiveSubmutationContractTest {

}

impl KotlinRecursiveSubmutationContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinRecursiveSubmutationContractTest_Mutation_ExampleMutationSelections {

}

impl KotlinRecursiveSubmutationContractTest_Mutation_ExampleMutationSelections {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<i32> {
        let size = ctx.arguments.triangle_size;
        return todo!("translate WhenExpression at Kotlin line 18");
    }
}
