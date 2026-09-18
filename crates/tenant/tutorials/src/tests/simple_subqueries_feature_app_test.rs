// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial11/SimpleSubqueriesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 15
pub struct SimpleSubqueriesFeatureAppTest {

}

impl SimpleSubqueriesFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ctx_query_fetches_greeting_from_query_root(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 176").trim_indent()).todo!("translate CallExpression at Kotlin line 183");
    }

    pub fn ctx_query_with_variables_passes_argument_to_subquery(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent()).todo!("translate CallExpression at Kotlin line 202");
    }

    pub fn ctx_mutation_executes_submutation_and_ctx_query_fetches_query_data(&self) {
        counter = 0;
        execute(todo!("translate StringTemplateExpression at Kotlin line 216").trim_indent()).todo!("translate CallExpression at Kotlin line 221");
    }
}

pub struct SimpleSubqueriesFeatureAppTest_Companion {
    pub counter: i32,
}

impl SimpleSubqueriesFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { counter: 0 }
    }
}

pub struct SimpleSubqueriesFeatureAppTest_GreetingResolver {

}

impl SimpleSubqueriesFeatureAppTest_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "Hello, World!".to_owned() }
}

pub struct SimpleSubqueriesFeatureAppTest_MultiplyResolver {

}

impl SimpleSubqueriesFeatureAppTest_MultiplyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.n * 2 }
}

pub struct SimpleSubqueriesFeatureAppTest_EnrichedResolver {

}

impl SimpleSubqueriesFeatureAppTest_EnrichedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> EnrichedGreeting { EnrichedGreeting::Builder::new(ctx)::build() }
}

pub struct SimpleSubqueriesFeatureAppTest_GreetingOperation {

}

impl SimpleSubqueriesFeatureAppTest_GreetingOperation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SimpleSubqueriesFeatureAppTest_MultiplyOperation {

}

impl SimpleSubqueriesFeatureAppTest_MultiplyOperation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SimpleSubqueriesFeatureAppTest_StepOperation {

}

impl SimpleSubqueriesFeatureAppTest_StepOperation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SimpleSubqueriesFeatureAppTest_MessageResolver {

}

impl SimpleSubqueriesFeatureAppTest_MessageResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let query_result = ctx.query(GreetingOperation);
        let greeting = query_result.get_greeting_or_throw().unwrap_or_else(|| "Hello".to_owned());
        return format!("{} (enriched)", greeting);
    }
}

pub struct SimpleSubqueriesFeatureAppTest_DoubledResolver {

}

impl SimpleSubqueriesFeatureAppTest_DoubledResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let input = ctx.arguments.input;
        let query_result = ctx.query(MultiplyOperation, map_of(todo!("translate BinaryExpression at Kotlin line 129")));
        return query_result.get_multiply_or_throw().unwrap_or_else(|| 0);
    }
}

pub struct SimpleSubqueriesFeatureAppTest_StepResolver {

}

impl SimpleSubqueriesFeatureAppTest_StepResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { todo!("translate PrefixExpression at Kotlin line 138") }
}

pub struct SimpleSubqueriesFeatureAppTest_PipelineResolver {

}

impl SimpleSubqueriesFeatureAppTest_PipelineResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let mutation_result = ctx.mutation(StepOperation);
        let new_count = mutation_result.get_step_or_throw().unwrap_or_else(|| 0);
        let query_result = ctx.query(GreetingOperation);
        let greeting = query_result.get_greeting_or_throw().unwrap_or_else(|| "Hello".to_owned());
        return format!("{} — step {}", greeting, new_count);
    }
}
