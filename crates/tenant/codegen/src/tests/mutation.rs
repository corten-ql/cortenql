// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Mutation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct Mutation {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl Mutation {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_create_order_or_throw(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_create_order_or_throw(&self) -> Option<Order> { TODO::new() }

    pub fn get_create_order(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_create_order(&self) -> Option<Order> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct Mutation_of {

}

impl Mutation_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Mutation { Builder::new(context)::apply(block)::build() }
}

pub struct Mutation_Builder {

}

impl Mutation_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_order(&self, value: Option<Order>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> Mutation { TODO::new() }
}

pub struct Mutation_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Mutation_Reflection {
    pub fn new() -> Self {
        Self { name: "Mutation".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 55") }
    }
}

pub struct Mutation_Fields {
    pub typename: Field<Mutation>,
    pub create_order: CompositeField<Mutation, Order>,
}

impl Mutation_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.mutation.reflection), create_order: viaduct.api.internal.CompositeFieldImpl::new("createOrder".to_owned(), viaduct.api.grts.mutation.reflection, viaduct.api.grts.order.reflection) }
    }
}
