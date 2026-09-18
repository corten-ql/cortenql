// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/roottypes/RootTypesSchemaClauseFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 12
pub struct GreetingQuery {

}

impl GreetingQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 15
pub struct SaveMessageMutation {

}

impl SaveMessageMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 18
pub struct RootTypesSchemaClauseFeatureAppTest {

}

impl RootTypesSchemaClauseFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomQuery_GreetingResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomQuery_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return todo!("translate StringTemplateExpression at Kotlin line 22");
    }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomQuery_EchoResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomQuery_EchoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return ctx.arguments.message;
    }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomQuery_SelectedGreetingResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomQuery_SelectedGreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.get_query_value().get_greeting_or_throw().unwrap_or_else(|| "".to_owned()) }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomQuery_QueriedGreetingResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomQuery_QueriedGreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return ctx.query(GreetingQuery, map_of(todo!("translate BinaryExpression at Kotlin line 41"))).get_greeting_or_throw().unwrap_or_else(|| "".to_owned());
    }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomMutation_SaveMessageResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomMutation_SaveMessageResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> SaveMessagePayload {
        let message_id = todo!("translate StringTemplateExpression at Kotlin line 48");
        return SaveMessagePayload::Builder::new(ctx)::message_id(message_id)::content(ctx.arguments.content)::build();
    }
}

pub struct RootTypesSchemaClauseFeatureAppTest_CustomMutation_RelayMessageResolver {

}

impl RootTypesSchemaClauseFeatureAppTest_CustomMutation_RelayMessageResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<SaveMessagePayload> {
        return ctx.mutation(SaveMessageMutation, map_of(todo!("translate BinaryExpression at Kotlin line 59"))).get_save_message_or_throw();
    }
}
