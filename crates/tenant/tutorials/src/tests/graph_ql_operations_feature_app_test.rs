// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial15/GraphQLOperationsFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 19
pub struct GraphQLOperationsFeatureAppTest {

}

impl GraphQLOperationsFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn query_operation_without_variables_runs_via_ctx_query(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 222").trim_indent()).todo!("translate CallExpression at Kotlin line 229");
    }

    pub fn query_operation_with_a_variable_runs_via_ctx_query(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 241").trim_indent()).todo!("translate CallExpression at Kotlin line 248");
    }

    pub fn query_operation_that_spreads_a_named_fragment_runs_via_ctx_query(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 260").trim_indent()).todo!("translate CallExpression at Kotlin line 267");
    }

    pub fn mutation_operation_runs_via_ctx_mutation(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 279").trim_indent()).todo!("translate CallExpression at Kotlin line 284");
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion {

}

impl GraphQLOperationsFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion_GreetingQuery {

}

impl GraphQLOperationsFeatureAppTest_Companion_GreetingQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion_EchoQuery {

}

impl GraphQLOperationsFeatureAppTest_Companion_EchoQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion_UserCardFragment {

}

impl GraphQLOperationsFeatureAppTest_Companion_UserCardFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion_UserCardQuery {

}

impl GraphQLOperationsFeatureAppTest_Companion_UserCardQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Companion_SaveMutation {

}

impl GraphQLOperationsFeatureAppTest_Companion_SaveMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLOperationsFeatureAppTest_Query_GreetingResolver {

}

impl GraphQLOperationsFeatureAppTest_Query_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "Hello, World!".to_owned() }
}

pub struct GraphQLOperationsFeatureAppTest_Query_EchoResolver {

}

impl GraphQLOperationsFeatureAppTest_Query_EchoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate StringTemplateExpression at Kotlin line 134") }
}

pub struct GraphQLOperationsFeatureAppTest_Query_UserResolver {

}

impl GraphQLOperationsFeatureAppTest_Query_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let id = ctx.arguments.id;
        return User::Builder::new(ctx)::id(id)::name(format!("User-{}", id))::build();
    }
}

pub struct GraphQLOperationsFeatureAppTest_Query_RunnerResolver {

}

impl GraphQLOperationsFeatureAppTest_Query_RunnerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Runner { Runner::Builder::new(ctx)::build() }
}

pub struct GraphQLOperationsFeatureAppTest_Runner_FetchGreetingResolver {

}

impl GraphQLOperationsFeatureAppTest_Runner_FetchGreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(GreetingQuery);
        return result.get_greeting_or_throw();
    }
}

pub struct GraphQLOperationsFeatureAppTest_Runner_FetchEchoResolver {

}

impl GraphQLOperationsFeatureAppTest_Runner_FetchEchoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(EchoQuery, map_of(todo!("translate BinaryExpression at Kotlin line 175")));
        return result.get_echo_or_throw();
    }
}

pub struct GraphQLOperationsFeatureAppTest_Runner_FetchUserCardResolver {

}

impl GraphQLOperationsFeatureAppTest_Runner_FetchUserCardResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.query(UserCardQuery, map_of(todo!("translate BinaryExpression at Kotlin line 189")));
        let user = result.get_user_or_throw().unwrap_or_else(|| error("user was null".to_owned()));
        return todo!("translate StringTemplateExpression at Kotlin line 191");
    }
}

pub struct GraphQLOperationsFeatureAppTest_Mutation_SaveResolver {

}

impl GraphQLOperationsFeatureAppTest_Mutation_SaveResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate StringTemplateExpression at Kotlin line 199") }
}

pub struct GraphQLOperationsFeatureAppTest_Mutation_RunSaveResolver {

}

impl GraphQLOperationsFeatureAppTest_Mutation_RunSaveResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = ctx.mutation(SaveMutation, map_of(todo!("translate BinaryExpression at Kotlin line 212")));
        return result.get_save_or_throw();
    }
}
