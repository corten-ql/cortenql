// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/CreateOrderInput.kt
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
pub struct CreateOrderInput {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub buyer_id: String,
    pub color: Option<Color>,
    pub amounts: Option<List<Double>>,
    pub note: Option<String>,
}

impl CreateOrderInput {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, buyer_id: todo!("derive property at Kotlin line 25"), color: todo!("derive property at Kotlin line 27"), amounts: todo!("derive property at Kotlin line 29"), note: todo!("derive property at Kotlin line 31") }
    }

    pub fn to_builder(&self) -> Inferred { Builder::new(self.context, self.graph_ql_input_object_type, self.input_data.to_mutable_map()) }
}

pub struct CreateOrderInput_of {

}

impl CreateOrderInput_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> CreateOrderInput { Builder::new(context)::apply(block)::build() }
}

pub struct CreateOrderInput_Builder {
    pub context: InternalContext,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
}

impl CreateOrderInput_Builder {
    pub fn new(context: InternalContext, graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { context, graph_ql_input_object_type, input_data }
    }

    pub fn buyer_id(&self, value: String) -> Builder { TODO::new() }

    pub fn color(&self, value: Option<Color>) -> Builder { TODO::new() }

    pub fn amounts(&self, value: Option<List<Double>>) -> Builder { TODO::new() }

    pub fn note(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn build(&self) -> CreateOrderInput { TODO::new() }
}

pub struct CreateOrderInput_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl CreateOrderInput_Reflection {
    pub fn new() -> Self {
        Self { name: "CreateOrderInput".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 72") }
    }
}

pub struct CreateOrderInput_Fields {
    pub typename: Field<CreateOrderInput>,
    pub buyer_id: Field<CreateOrderInput>,
    pub color: CompositeField<CreateOrderInput, Color>,
    pub amounts: Field<CreateOrderInput>,
    pub note: Field<CreateOrderInput>,
}

impl CreateOrderInput_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.create_order_input.reflection), buyer_id: viaduct.api.internal.FieldImpl::new("buyerId".to_owned(), viaduct.api.grts.create_order_input.reflection), color: viaduct.api.internal.CompositeFieldImpl::new("color".to_owned(), viaduct.api.grts.create_order_input.reflection, viaduct.api.grts.color.reflection), amounts: viaduct.api.internal.FieldImpl::new("amounts".to_owned(), viaduct.api.grts.create_order_input.reflection), note: viaduct.api.internal.FieldImpl::new("note".to_owned(), viaduct.api.grts.create_order_input.reflection) }
    }
}
