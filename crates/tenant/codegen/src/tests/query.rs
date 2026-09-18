// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Query.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct Query {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl Query {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_order_or_throw(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_order_or_throw(&self) -> Option<Order> { TODO::new() }

    pub fn get_order(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_order(&self) -> Option<Order> { TODO::new() }

    pub fn get_top_user_or_throw(&self, alias: Option<String>) -> Option<User> { TODO::new() }

    pub fn get_top_user_or_throw(&self) -> Option<User> { TODO::new() }

    pub fn get_top_user(&self, alias: Option<String>) -> Option<User> { TODO::new() }

    pub fn get_top_user(&self) -> Option<User> { TODO::new() }

    pub fn get_popular_orders_or_throw(&self, alias: Option<String>) -> List<Order> { TODO::new() }

    pub fn get_popular_orders_or_throw(&self) -> List<Order> { TODO::new() }

    pub fn get_popular_orders(&self, alias: Option<String>) -> Option<List<Order>> { TODO::new() }

    pub fn get_popular_orders(&self) -> Option<List<Order>> { TODO::new() }

    pub fn get_trending_users_or_throw(&self, alias: Option<String>) -> List<User> { TODO::new() }

    pub fn get_trending_users_or_throw(&self) -> List<User> { TODO::new() }

    pub fn get_trending_users(&self, alias: Option<String>) -> Option<List<User>> { TODO::new() }

    pub fn get_trending_users(&self) -> Option<List<User>> { TODO::new() }

    pub fn get_orders_connection_or_throw(&self, alias: Option<String>) -> Option<OrderConnection> { TODO::new() }

    pub fn get_orders_connection_or_throw(&self) -> Option<OrderConnection> { TODO::new() }

    pub fn get_orders_connection(&self, alias: Option<String>) -> Option<OrderConnection> { TODO::new() }

    pub fn get_orders_connection(&self) -> Option<OrderConnection> { TODO::new() }

    pub fn get_node_or_throw(&self, alias: Option<String>) -> Option<Node> { TODO::new() }

    pub fn get_node_or_throw(&self) -> Option<Node> { TODO::new() }

    pub fn get_node(&self, alias: Option<String>) -> Option<Node> { TODO::new() }

    pub fn get_node(&self) -> Option<Node> { TODO::new() }

    pub fn get_nodes_or_throw(&self, alias: Option<String>) -> List<Option<Node>> { TODO::new() }

    pub fn get_nodes_or_throw(&self) -> List<Option<Node>> { TODO::new() }

    pub fn get_nodes(&self, alias: Option<String>) -> Option<List<Option<Node>>> { TODO::new() }

    pub fn get_nodes(&self) -> Option<List<Option<Node>>> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct Query_Companion {

}

impl Query_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn order(&self, configure: Inferred) -> RootFieldCall<Order> { OrderRootFieldCall::new(configure) }

    pub fn top_user(&self) -> RootFieldCall<User> { TopUserRootFieldCall }

    pub fn orders_connection(&self, configure: Inferred) -> RootFieldCall<OrderConnection> { OrdersConnectionRootFieldCall::new(configure) }
}

pub struct Query_OrderArguments {
    arguments: Builder,
}

impl Query_OrderArguments {
    pub fn new(arguments: Builder) -> Self {
        Self { arguments }
    }

    pub fn id(&self, value: String) -> OrderArguments { todo!("translate CallExpression at Kotlin line 73") }
}

pub struct Query_OrdersConnectionArguments {
    arguments: Builder,
}

impl Query_OrdersConnectionArguments {
    pub fn new(arguments: Builder) -> Self {
        Self { arguments }
    }

    pub fn first(&self, value: Int) -> OrdersConnectionArguments { todo!("translate CallExpression at Kotlin line 83") }

    pub fn after(&self, value: Option<String>) -> OrdersConnectionArguments { todo!("translate CallExpression at Kotlin line 87") }
}

pub struct Query_OrderRootFieldCall {
    configure: Inferred,
}

impl Query_OrderRootFieldCall {
    pub fn new(configure: Inferred) -> Self {
        Self { configure }
    }

    pub fn field(&self) -> RootObjectField<KotlinAny, Order, Arguments> { Fields::order }

    pub fn arguments(&self, context: ExecutionContext) -> Arguments {
        let arguments = viaduct.api.grts.query_order_arguments.Builder::new(context);
        self.configure.invoke(OrderArguments::new(arguments));
        return arguments.build();
    }
}

pub struct Query_TopUserRootFieldCall {

}

impl Query_TopUserRootFieldCall {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field(&self) -> RootObjectField<KotlinAny, User, Arguments> { Fields::top_user }

    pub fn arguments(&self, context: ExecutionContext) -> Arguments {
        return viaduct.api.types.arguments.no_arguments;
    }
}

pub struct Query_OrdersConnectionRootFieldCall {
    configure: Inferred,
}

impl Query_OrdersConnectionRootFieldCall {
    pub fn new(configure: Inferred) -> Self {
        Self { configure }
    }

    pub fn field(&self) -> RootObjectField<KotlinAny, OrderConnection, Arguments> { Fields::orders_connection }

    pub fn arguments(&self, context: ExecutionContext) -> Arguments {
        let arguments = viaduct.api.grts.query_orders_connection_arguments.Builder::new(context);
        self.configure.invoke(OrdersConnectionArguments::new(arguments));
        return arguments.build();
    }
}

pub struct Query_of {

}

impl Query_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Query { Builder::new(context)::apply(block)::build() }
}

pub struct Query_Builder {

}

impl Query_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn order(&self, value: Option<Order>) -> Builder { TODO::new() }

    pub fn top_user(&self, value: Option<User>) -> Builder { TODO::new() }

    pub fn popular_orders(&self, value: List<Order>) -> Builder { TODO::new() }

    pub fn trending_users(&self, value: List<User>) -> Builder { TODO::new() }

    pub fn orders_connection(&self, value: Option<OrderConnection>) -> Builder { TODO::new() }

    pub fn node(&self, value: Option<Node>) -> Builder { TODO::new() }

    pub fn nodes(&self, value: List<Option<Node>>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> Query { TODO::new() }
}

pub struct Query_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Query_Reflection {
    pub fn new() -> Self {
        Self { name: "Query".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 179") }
    }
}

pub struct Query_Fields {
    pub typename: Field<Query>,
    pub order: RootObjectField<Query, Order, Query_Order_Arguments>,
    pub top_user: RootObjectField<Query, User, NoArguments>,
    pub popular_orders: CompositeField<Query, Order>,
    pub trending_users: CompositeField<Query, User>,
    pub orders_connection: RootObjectField<Query, OrderConnection, Query_OrdersConnection_Arguments>,
    pub node: CompositeField<Query, Node>,
    pub nodes: CompositeField<Query, Node>,
}

impl Query_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.query.reflection), order: viaduct.api.internal.RootObjectFieldImpl::new("order".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.order.reflection, vec!["order".to_owned()]), top_user: viaduct.api.internal.RootObjectFieldImpl::new("topUser".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.user.reflection, vec!["topUser".to_owned()]), popular_orders: viaduct.api.internal.CompositeFieldImpl::new("popularOrders".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.order.reflection), trending_users: viaduct.api.internal.CompositeFieldImpl::new("trendingUsers".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.user.reflection), orders_connection: viaduct.api.internal.RootObjectFieldImpl::new("ordersConnection".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.order_connection.reflection, vec!["ordersConnection".to_owned()]), node: viaduct.api.internal.CompositeFieldImpl::new("node".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.node.reflection), nodes: viaduct.api.internal.CompositeFieldImpl::new("nodes".to_owned(), viaduct.api.grts.query.reflection, viaduct.api.grts.node.reflection) }
    }
}
