// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/subqueryexecution/KotlinSubqueryExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::grt::GRT;

// Kotlin line 22
pub struct IncrementCounterMutation {

}

impl IncrementCounterMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 25
pub struct FirstLastNameQuery {

}

impl FirstLastNameQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 28
pub struct ProfileQuery {

}

impl ProfileQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 31
pub struct RootValueQuery {

}

impl RootValueQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 34
pub struct BaseValueQuery {

}

impl BaseValueQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 37
pub struct MultiplyQuery {

}

impl MultiplyQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 40
pub struct GreetQuery {

}

impl GreetQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 43
pub struct MutationWithMultiplier {

}

impl MutationWithMultiplier {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 46
pub struct UnsupportedVariable {

}

impl UnsupportedVariable {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 48
async fn subquery_value(mode: String, query: Box<dyn Fn(HashMap<String, Option<KotlinAny>>) -> Query>) -> String {
    let result = todo!("translate CallExpression at Kotlin line 52");
    return SubqueryExecutionFixtures::query_value(mode, result.get_or_null(), result.exception_or_null());
}

// Kotlin line 58
fn subquery_item_value<T>(resolve: Box<dyn Fn() -> T>) -> FieldValue<T> { run_catching(resolve).fold(todo!("translate LambdaExpression at Kotlin line 60"), todo!("translate LambdaExpression at Kotlin line 61")) }

// Kotlin line 64
pub struct KotlinSubqueryExecutionContractTest {

}

impl KotlinSubqueryExecutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn reset_counter_before_test(&self) {
        counter = 0;
    }

    pub fn reset_counter(&self) {
        counter = 0;
    }
}

pub struct KotlinSubqueryExecutionContractTest_Companion {
    pub counter: i32,
}

impl KotlinSubqueryExecutionContractTest_Companion {
    pub fn new() -> Self {
        Self { counter: 0 }
    }
}

pub struct KotlinSubqueryExecutionContractTest_RecoverSubqueryResolver {

}

impl KotlinSubqueryExecutionContractTest_RecoverSubqueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate CallExpression at Kotlin line 71") }
}

pub struct KotlinSubqueryExecutionContractTest_RecoverUnboundSubqueryResolver {

}

impl KotlinSubqueryExecutionContractTest_RecoverUnboundSubqueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = todo!("translate CallExpression at Kotlin line 77");
        return SubqueryExecutionFixtures::recover_unbound_variable(result.exception_or_null());
    }
}

pub struct KotlinSubqueryExecutionContractTest_RecoverSubmutationResolver {

}

impl KotlinSubqueryExecutionContractTest_RecoverSubmutationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let result = todo!("translate CallExpression at Kotlin line 85");
        return SubqueryExecutionFixtures::recover_mutation_failure(result.exception_or_null());
    }
}

pub struct KotlinSubqueryExecutionContractTest_SubqueryItemsResolver {

}

impl KotlinSubqueryExecutionContractTest_SubqueryItemsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<SubqueryItem> { SubqueryExecutionFixtures::batch_modes::todo!("translate CallExpression at Kotlin line 94") }
}

pub struct KotlinSubqueryExecutionContractTest_BatchSubqueryResolver {

}

impl KotlinSubqueryExecutionContractTest_BatchSubqueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<String>> { contexts.todo!("translate CallExpression at Kotlin line 100") }
}

pub struct KotlinSubqueryExecutionContractTest_SubqueryNodeResolver {

}

impl KotlinSubqueryExecutionContractTest_SubqueryNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> SubqueryNode { SubqueryNode::Builder::new(ctx)::id(ctx.id)::value(todo!("translate CallExpression at Kotlin line 111"))::build() }
}

pub struct KotlinSubqueryExecutionContractTest_BatchedSubqueryNodeResolver {

}

impl KotlinSubqueryExecutionContractTest_BatchedSubqueryNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> HashMap<Context, FieldValue<BatchedSubqueryNode>> { contexts.todo!("translate CallExpression at Kotlin line 117") }
}

pub struct KotlinSubqueryExecutionContractTest_Query_RootValueResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_RootValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { 42 }
}

pub struct KotlinSubqueryExecutionContractTest_Query_FirstNameResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_FirstNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "Alice".to_owned() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_LastNameResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_LastNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "Smith".to_owned() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_MultiplyResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_MultiplyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.n * 2 }
}

pub struct KotlinSubqueryExecutionContractTest_Query_GreetResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_GreetResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate StringTemplateExpression at Kotlin line 159") }
}

pub struct KotlinSubqueryExecutionContractTest_Query_GreetWithoutNameResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_GreetWithoutNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { ctx.query(GreetQuery, map_of(todo!("translate BinaryExpression at Kotlin line 164"))).get_greet_or_throw() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_ContainerResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_ContainerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Container { Container::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_UserResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User { User::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_CalculatorResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_CalculatorResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Calculator { Calculator::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_Level1Resolver {

}

impl KotlinSubqueryExecutionContractTest_Query_Level1Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Level1 { Level1::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Query_BaseValueResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_BaseValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { 10 }
}

pub struct KotlinSubqueryExecutionContractTest_Query_CounterValueResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_CounterValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { counter }
}

pub struct KotlinSubqueryExecutionContractTest_Mutation_IncrementCounterResolver {

}

impl KotlinSubqueryExecutionContractTest_Mutation_IncrementCounterResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { todo!("translate PrefixExpression at Kotlin line 199") }
}

pub struct KotlinSubqueryExecutionContractTest_Mutation_TriggerNestedMutationResolver {

}

impl KotlinSubqueryExecutionContractTest_Mutation_TriggerNestedMutationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let mutation_result = ctx.mutation(IncrementCounterMutation);
        return mutation_result.get_increment_counter_or_throw().unwrap_or_else(|| 0);
    }
}

pub struct KotlinSubqueryExecutionContractTest_Mutation_FetchFromQueryDuringMutationResolver {

}

impl KotlinSubqueryExecutionContractTest_Mutation_FetchFromQueryDuringMutationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let query_result = ctx.query(FirstLastNameQuery);
        let first = query_result.get_first_name_or_throw().unwrap_or_else(|| "".to_owned());
        let last = query_result.get_last_name_or_throw().unwrap_or_else(|| "".to_owned());
        return format!("Mutation processed for: {} {}", first, last);
    }
}

pub struct KotlinSubqueryExecutionContractTest_Query_ProfileResolver {

}

impl KotlinSubqueryExecutionContractTest_Query_ProfileResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Profile { Profile::Builder::new(ctx)::first_name("Jane".to_owned())::last_name("Doe".to_owned())::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Container_DerivedFromNestedQueryResolver {

}

impl KotlinSubqueryExecutionContractTest_Container_DerivedFromNestedQueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let query_result = ctx.query(ProfileQuery);
        return todo!("translate SafeQualifiedExpression at Kotlin line 229").unwrap_or_else(|| "".to_owned());
    }
}

pub struct KotlinSubqueryExecutionContractTest_Container_DerivedFromQueryResolver {

}

impl KotlinSubqueryExecutionContractTest_Container_DerivedFromQueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let query_result = ctx.query(RootValueQuery);
        let root_value = query_result.get_root_value_or_throw().unwrap_or_else(|| 0);
        return root_value * 2;
    }
}

pub struct KotlinSubqueryExecutionContractTest_Container_ViaQuerySelectionsResolver {

}

impl KotlinSubqueryExecutionContractTest_Container_ViaQuerySelectionsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_query_value().get_root_value_or_throw().unwrap_or_else(|| 0) }
}

pub struct KotlinSubqueryExecutionContractTest_Container_ViaCtxQueryResolver {

}

impl KotlinSubqueryExecutionContractTest_Container_ViaCtxQueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let result = ctx.query(RootValueQuery);
        return result.get_root_value_or_throw().unwrap_or_else(|| 0);
    }
}

pub struct KotlinSubqueryExecutionContractTest_User_FullNameResolver {

}

impl KotlinSubqueryExecutionContractTest_User_FullNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let query_result = ctx.query(FirstLastNameQuery);
        let first = query_result.get_first_name_or_throw().unwrap_or_else(|| "".to_owned());
        let last = query_result.get_last_name_or_throw().unwrap_or_else(|| "".to_owned());
        return format!("{} {}", first, last);
    }
}

pub struct KotlinSubqueryExecutionContractTest_Calculator_DoubleResolver {

}

impl KotlinSubqueryExecutionContractTest_Calculator_DoubleResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let input = ctx.arguments.input;
        let query_result = ctx.query(MultiplyQuery, map_of(todo!("translate BinaryExpression at Kotlin line 269")));
        return query_result.get_multiply_or_throw().unwrap_or_else(|| 0);
    }
}

pub struct KotlinSubqueryExecutionContractTest_Level1_Level2Resolver {

}

impl KotlinSubqueryExecutionContractTest_Level1_Level2Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Level2 { Level2::Builder::new(ctx)::build() }
}

pub struct KotlinSubqueryExecutionContractTest_Level2_DerivedValueResolver {

}

impl KotlinSubqueryExecutionContractTest_Level2_DerivedValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let result = ctx.query(BaseValueQuery);
        return (result.get_base_value_or_throw().unwrap_or_else(|| 0)) * 3;
    }
}

pub struct KotlinSubqueryExecutionContractTest_Container_QueryWithVariablesResolver {

}

impl KotlinSubqueryExecutionContractTest_Container_QueryWithVariablesResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let multiplier = ctx.arguments.multiplier;
        let result = ctx.query(MultiplyQuery, map_of(todo!("translate BinaryExpression at Kotlin line 291")));
        return result.get_multiply_or_throw().unwrap_or_else(|| 0);
    }
}

pub struct KotlinSubqueryExecutionContractTest_Mutation_MutationWithVariablesResolver {

}

impl KotlinSubqueryExecutionContractTest_Mutation_MutationWithVariablesResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let multiplier = ctx.arguments.multiplier;
        SubqueryExecutionFixtures::validate_mutation_multiplier(multiplier);
        let mutation_result = ctx.mutation(IncrementCounterMutation);
        let counter_value = mutation_result.get_increment_counter_or_throw().unwrap_or_else(|| 0);
        return counter_value * multiplier;
    }
}

pub struct KotlinSubqueryExecutionContractTest_Mutation_QueryWithVariablesFromMutationResolver {

}

impl KotlinSubqueryExecutionContractTest_Mutation_QueryWithVariablesFromMutationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let n = ctx.arguments.n;
        let query_result = ctx.query(MultiplyQuery, map_of(todo!("translate BinaryExpression at Kotlin line 311")));
        return query_result.get_multiply_or_throw().unwrap_or_else(|| 0);
    }
}
