// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/OrderEdge.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct OrderEdge {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl OrderEdge {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_cursor_or_throw(&self, alias: Option<String>) -> String { TODO::new() }

    pub fn get_cursor_or_throw(&self) -> String { TODO::new() }

    pub fn get_cursor(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_cursor(&self) -> Option<String> { TODO::new() }

    pub fn get_node_or_throw(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_node_or_throw(&self) -> Option<Order> { TODO::new() }

    pub fn get_node(&self, alias: Option<String>) -> Option<Order> { TODO::new() }

    pub fn get_node(&self) -> Option<Order> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct OrderEdge_of {

}

impl OrderEdge_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> OrderEdge { Builder::new(context)::apply(block)::build() }
}

pub struct OrderEdge_Builder {

}

impl OrderEdge_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn cursor(&self, value: String) -> Builder { TODO::new() }

    pub fn node(&self, value: Option<Order>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> OrderEdge { TODO::new() }
}

pub struct OrderEdge_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl OrderEdge_Reflection {
    pub fn new() -> Self {
        Self { name: "OrderEdge".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 62") }
    }
}

pub struct OrderEdge_Fields {
    pub typename: Field<OrderEdge>,
    pub cursor: Field<OrderEdge>,
    pub node: CompositeField<OrderEdge, Order>,
}

impl OrderEdge_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.order_edge.reflection), cursor: viaduct.api.internal.FieldImpl::new("cursor".to_owned(), viaduct.api.grts.order_edge.reflection), node: viaduct.api.internal.CompositeFieldImpl::new("node".to_owned(), viaduct.api.grts.order_edge.reflection, viaduct.api.grts.order.reflection) }
    }
}
