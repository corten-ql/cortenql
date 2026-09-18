// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/subqueryvariables/KotlinSubqueryVariablesContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 11
pub struct EchoInputQuery {

}

impl EchoInputQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 14
pub struct KotlinSubqueryVariablesContractTest {

}

impl KotlinSubqueryVariablesContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinSubqueryVariablesContractTest_Query_ContainerResolver {

}

impl KotlinSubqueryVariablesContractTest_Query_ContainerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Container { Container::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryVariablesContractTest_Query_EchoInputResolver {

}

impl KotlinSubqueryVariablesContractTest_Query_EchoInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let input = ctx.arguments.input;
        return todo!("translate StringTemplateExpression at Kotlin line 24");
    }
}

pub struct KotlinSubqueryVariablesContractTest_Container_QueryWithInputVariableResolver {

}

impl KotlinSubqueryVariablesContractTest_Container_QueryWithInputVariableResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(EchoInputQuery, map_of(todo!("translate BinaryExpression at Kotlin line 31")));
        return result.get_echo_input_or_throw();
    }
}
