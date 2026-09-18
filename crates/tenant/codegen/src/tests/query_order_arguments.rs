// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Query_Order_Arguments.kt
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
pub struct Query_Order_Arguments {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub id: String,
}

impl Query_Order_Arguments {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, id: todo!("derive property at Kotlin line 25") }
    }

    pub fn to_builder(&self) -> Inferred { Builder::new(self.context, self.graph_ql_input_object_type, self.input_data.to_mutable_map()) }
}

pub struct Query_Order_Arguments_of {

}

impl Query_Order_Arguments_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Query_Order_Arguments { Builder::new(context)::apply(block)::build() }
}

pub struct Query_Order_Arguments_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl Query_Order_Arguments_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data }
    }

    pub fn id(&self, value: String) -> Builder { TODO::new() }

    pub fn build(&self) -> Query_Order_Arguments { TODO::new() }
}

pub struct Query_Order_Arguments_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Query_Order_Arguments_Reflection {
    pub fn new() -> Self {
        Self { name: "Query_Order_Arguments".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 60") }
    }
}

pub struct Query_Order_Arguments_Fields {
    pub typename: Field<Query_Order_Arguments>,
    pub id: Field<Query_Order_Arguments>,
}

impl Query_Order_Arguments_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.query_order_arguments.reflection), id: viaduct.api.internal.FieldImpl::new("id".to_owned(), viaduct.api.grts.query_order_arguments.reflection) }
    }
}
