// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Query_OrdersConnection_Arguments.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::input_type_factory::InputTypeFactory;
use vd_tenant_api::input_value_builder::InputValueBuilder;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::internal_context::internal;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::input::Input;

// Kotlin line 15
pub struct Query_OrdersConnection_Arguments {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub first: Int,
    pub after: Option<String>,
}

impl Query_OrdersConnection_Arguments {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, first: todo!("derive property at Kotlin line 25"), after: todo!("derive property at Kotlin line 27") }
    }

    pub fn to_builder(&self) -> Inferred { Builder::new(self.context, self.graph_ql_input_object_type, self.input_data.to_mutable_map()) }
}

pub struct Query_OrdersConnection_Arguments_of {

}

impl Query_OrdersConnection_Arguments_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Query_OrdersConnection_Arguments { Builder::new(context)::apply(block)::build() }
}

pub struct Query_OrdersConnection_Arguments_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl Query_OrdersConnection_Arguments_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data }
    }

    pub fn first(&self, value: Int) -> Builder { TODO::new() }

    pub fn after(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn build(&self) -> Query_OrdersConnection_Arguments { TODO::new() }
}

pub struct Query_OrdersConnection_Arguments_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Query_OrdersConnection_Arguments_Reflection {
    pub fn new() -> Self {
        Self { name: "Query_OrdersConnection_Arguments".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 64") }
    }
}

pub struct Query_OrdersConnection_Arguments_Fields {
    pub typename: Field<Query_OrdersConnection_Arguments>,
    pub first: Field<Query_OrdersConnection_Arguments>,
    pub after: Field<Query_OrdersConnection_Arguments>,
}

impl Query_OrdersConnection_Arguments_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.query_orders_connection_arguments.reflection), first: viaduct.api.internal.FieldImpl::new("first".to_owned(), viaduct.api.grts.query_orders_connection_arguments.reflection), after: viaduct.api.internal.FieldImpl::new("after".to_owned(), viaduct.api.grts.query_orders_connection_arguments.reflection) }
    }
}
