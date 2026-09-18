// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/operationfromannotation/KotlinOperationFromAnnotationContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 17
pub struct EchoQuery {

}

impl EchoQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 20
pub struct RecordMutation {

}

impl RecordMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 23
pub struct GreeterFieldsFragment {

}

impl GreeterFieldsFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 27
pub struct GreeterQuery {

}

impl GreeterQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 30
pub struct KotlinOperationFromAnnotationContractTest {

}

impl KotlinOperationFromAnnotationContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinOperationFromAnnotationContractTest_Query_ContainerResolver {

}

impl KotlinOperationFromAnnotationContractTest_Query_ContainerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Container { Container::Builder::new(ctx)::build() }
}

pub struct KotlinOperationFromAnnotationContractTest_Query_EchoResolver {

}

impl KotlinOperationFromAnnotationContractTest_Query_EchoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate StringTemplateExpression at Kotlin line 38") }
}

pub struct KotlinOperationFromAnnotationContractTest_Query_GreeterResolver {

}

impl KotlinOperationFromAnnotationContractTest_Query_GreeterResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Greeter { Greeter::Builder::new(ctx)::text("hi".to_owned())::build() }
}

pub struct KotlinOperationFromAnnotationContractTest_Mutation_RecordResolver {

}

impl KotlinOperationFromAnnotationContractTest_Mutation_RecordResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate StringTemplateExpression at Kotlin line 48") }
}

pub struct KotlinOperationFromAnnotationContractTest_Container_RunQueryWithFragmentResolver {

}

impl KotlinOperationFromAnnotationContractTest_Container_RunQueryWithFragmentResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(GreeterQuery);
        return todo!("translate SafeQualifiedExpression at Kotlin line 55").unwrap_or_else(|| error("greeter was null".to_owned()));
    }
}

pub struct KotlinOperationFromAnnotationContractTest_Container_RunQueryOperationResolver {

}

impl KotlinOperationFromAnnotationContractTest_Container_RunQueryOperationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(EchoQuery, map_of(todo!("translate BinaryExpression at Kotlin line 62")));
        return result.get_echo_or_throw();
    }
}

pub struct KotlinOperationFromAnnotationContractTest_Mutation_RunMutationOperationResolver {

}

impl KotlinOperationFromAnnotationContractTest_Mutation_RunMutationOperationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.mutation(RecordMutation, map_of(todo!("translate BinaryExpression at Kotlin line 70")));
        return result.get_record_or_throw();
    }
}
