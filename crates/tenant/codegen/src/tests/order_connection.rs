// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/OrderConnection.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::connection_builder::ConnectionBuilder;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 14
pub struct OrderConnection {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl OrderConnection {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_edges_or_throw(&self, alias: Option<String>) -> List<OrderEdge> { TODO::new() }

    pub fn get_edges_or_throw(&self) -> List<OrderEdge> { TODO::new() }

    pub fn get_edges(&self, alias: Option<String>) -> Option<List<OrderEdge>> { TODO::new() }

    pub fn get_edges(&self) -> Option<List<OrderEdge>> { TODO::new() }

    pub fn get_page_info_or_throw(&self, alias: Option<String>) -> Option<PageInfo> { TODO::new() }

    pub fn get_page_info_or_throw(&self) -> Option<PageInfo> { TODO::new() }

    pub fn get_page_info(&self, alias: Option<String>) -> Option<PageInfo> { TODO::new() }

    pub fn get_page_info(&self) -> Option<PageInfo> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct OrderConnection_of {

}

impl OrderConnection_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> OrderConnection { Builder::new(context)::apply(block)::build() }
}

pub struct OrderConnection_Builder {

}

impl OrderConnection_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn edges(&self, value: List<OrderEdge>) -> Builder { TODO::new() }

    pub fn page_info(&self, value: Option<PageInfo>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> OrderConnection {
        todo!("translate AnnotatedExpression at Kotlin line 65");
        return TODO::new();
    }
}

pub struct OrderConnection_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl OrderConnection_Reflection {
    pub fn new() -> Self {
        Self { name: "OrderConnection".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 74") }
    }
}

pub struct OrderConnection_Fields {
    pub typename: Field<OrderConnection>,
    pub edges: CompositeField<OrderConnection, OrderEdge>,
    pub page_info: CompositeField<OrderConnection, PageInfo>,
}

impl OrderConnection_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.order_connection.reflection), edges: viaduct.api.internal.CompositeFieldImpl::new("edges".to_owned(), viaduct.api.grts.order_connection.reflection, viaduct.api.grts.order_edge.reflection), page_info: viaduct.api.internal.CompositeFieldImpl::new("pageInfo".to_owned(), viaduct.api.grts.order_connection.reflection, viaduct.api.grts.page_info.reflection) }
    }
}
