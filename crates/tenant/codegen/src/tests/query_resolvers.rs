// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/resolvers/QueryResolvers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::resolver_for::ResolverFor;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::field_value::FieldValue;

// Kotlin line 13
pub struct QueryResolvers {

}

impl QueryResolvers {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct QueryResolvers_Order {

}

impl QueryResolvers_Order {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Order> { todo!("missing body at Kotlin line 21") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 26"))) }
}

pub struct QueryResolvers_Order_Context {
    inner: FieldExecutionContext<Query, Query, Query_Order_Arguments, Order>,
}

impl QueryResolvers_Order_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, Query_Order_Arguments, Order>) -> Self {
        Self { inner }
    }
}

pub struct QueryResolvers_TopUser {

}

impl QueryResolvers_TopUser {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<User> { todo!("missing body at Kotlin line 41") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 46"))) }
}

pub struct QueryResolvers_TopUser_Context {
    inner: FieldExecutionContext<Query, Query, NoArguments, User>,
}

impl QueryResolvers_TopUser_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, NoArguments, User>) -> Self {
        Self { inner }
    }

    pub fn selections(&self) -> SelectionSet<User> { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 35")).selections() }

    pub fn owned_selections(&self) -> SelectionSet<User> { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 39")).owned_selections() }
}

pub struct QueryResolvers_PopularOrders {

}

impl QueryResolvers_PopularOrders {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<List<Order>>> { todo!("missing body at Kotlin line 54") }

    pub async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> Option<KotlinAny> { batch_resolve(contexts.todo!("translate CallExpression at Kotlin line 59")) }
}

pub struct QueryResolvers_PopularOrders_Context {
    inner: FieldExecutionContext<Query, Query, NoArguments, Order>,
}

impl QueryResolvers_PopularOrders_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, NoArguments, Order>) -> Self {
        Self { inner }
    }
}

pub struct QueryResolvers_TrendingUsers {

}

impl QueryResolvers_TrendingUsers {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<List<User>>> { todo!("missing body at Kotlin line 74") }

    pub async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> Option<KotlinAny> { batch_resolve(contexts.todo!("translate CallExpression at Kotlin line 79")) }
}

pub struct QueryResolvers_TrendingUsers_Context {
    inner: FieldExecutionContext<Query, Query, NoArguments, User>,
}

impl QueryResolvers_TrendingUsers_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, NoArguments, User>) -> Self {
        Self { inner }
    }

    pub fn selections(&self) -> SelectionSet<User> { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 68")).selections() }

    pub fn owned_selections(&self) -> SelectionSet<User> { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 72")).owned_selections() }
}

pub struct QueryResolvers_OrdersConnection {

}

impl QueryResolvers_OrdersConnection {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<OrderConnection> { todo!("missing body at Kotlin line 87") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 92"))) }
}

pub struct QueryResolvers_OrdersConnection_Context {
    inner: ConnectionFieldExecutionContext<Query, Query, Query_OrdersConnection_Arguments, OrderConnection>,
}

impl QueryResolvers_OrdersConnection_Context {
    pub fn new(inner: ConnectionFieldExecutionContext<Query, Query, Query_OrdersConnection_Arguments, OrderConnection>) -> Self {
        Self { inner }
    }
}

pub struct QueryResolvers_Node {

}

impl QueryResolvers_Node {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<Node> { todo!("missing body at Kotlin line 100") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 105"))) }
}

pub struct QueryResolvers_Node_Context {
    inner: FieldExecutionContext<Query, Query, Query_Node_Arguments, Node>,
}

impl QueryResolvers_Node_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, Query_Node_Arguments, Node>) -> Self {
        Self { inner }
    }
}

pub struct QueryResolvers_Nodes {

}

impl QueryResolvers_Nodes {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> List<Option<Node>> { todo!("missing body at Kotlin line 113") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 118"))) }
}

pub struct QueryResolvers_Nodes_Context {
    inner: FieldExecutionContext<Query, Query, Query_Nodes_Arguments, Node>,
}

impl QueryResolvers_Nodes_Context {
    pub fn new(inner: FieldExecutionContext<Query, Query, Query_Nodes_Arguments, Node>) -> Self {
        Self { inner }
    }
}
