// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Order.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct Order {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl Order {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_id_or_throw(&self, alias: Option<String>) -> GlobalID<Order> { TODO::new() }

    pub fn get_id_or_throw(&self) -> GlobalID<Order> { TODO::new() }

    pub fn get_id(&self, alias: Option<String>) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_id(&self) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_status_or_throw(&self, alias: Option<String>) -> OrderStatus { TODO::new() }

    pub fn get_status_or_throw(&self) -> OrderStatus { TODO::new() }

    pub fn get_status(&self, alias: Option<String>) -> Option<OrderStatus> { TODO::new() }

    pub fn get_status(&self) -> Option<OrderStatus> { TODO::new() }

    pub fn get_total_or_throw(&self, alias: Option<String>) -> Money { TODO::new() }

    pub fn get_total_or_throw(&self) -> Money { TODO::new() }

    pub fn get_total(&self, alias: Option<String>) -> Option<Money> { TODO::new() }

    pub fn get_total(&self) -> Option<Money> { TODO::new() }

    pub fn get_created_at_or_throw(&self, alias: Option<String>) -> String { TODO::new() }

    pub fn get_created_at_or_throw(&self) -> String { TODO::new() }

    pub fn get_created_at(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_created_at(&self) -> Option<String> { TODO::new() }

    pub fn get_updated_at_or_throw(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_updated_at_or_throw(&self) -> Option<String> { TODO::new() }

    pub fn get_updated_at(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_updated_at(&self) -> Option<String> { TODO::new() }

    pub fn get_audit_trail_or_throw(&self, alias: Option<String>) -> Option<List<String>> { TODO::new() }

    pub fn get_audit_trail_or_throw(&self) -> Option<List<String>> { TODO::new() }

    pub fn get_audit_trail(&self, alias: Option<String>) -> Option<List<String>> { TODO::new() }

    pub fn get_audit_trail(&self) -> Option<List<String>> { TODO::new() }

    pub fn get_buyer_or_throw(&self, alias: Option<String>) -> User { TODO::new() }

    pub fn get_buyer_or_throw(&self) -> User { TODO::new() }

    pub fn get_buyer(&self, alias: Option<String>) -> Option<User> { TODO::new() }

    pub fn get_buyer(&self) -> Option<User> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct Order_of {

}

impl Order_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Order { Builder::new(context)::apply(block)::build() }
}

pub struct Order_Builder {

}

impl Order_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn id(&self, value: GlobalID<Order>) -> Builder { TODO::new() }

    pub fn status(&self, value: OrderStatus) -> Builder { TODO::new() }

    pub fn total(&self, value: Money) -> Builder { TODO::new() }

    pub fn created_at(&self, value: String) -> Builder { TODO::new() }

    pub fn updated_at(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn audit_trail(&self, value: Option<List<String>>) -> Builder { TODO::new() }

    pub fn buyer(&self, value: User) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> Order { TODO::new() }
}

pub struct Order_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Order_Reflection {
    pub fn new() -> Self {
        Self { name: "Order".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 97") }
    }
}

pub struct Order_Fields {
    pub typename: Field<Order>,
    pub id: Field<Order>,
    pub status: CompositeField<Order, OrderStatus>,
    pub total: CompositeField<Order, Money>,
    pub created_at: Field<Order>,
    pub updated_at: Field<Order>,
    pub audit_trail: Field<Order>,
    pub buyer: CompositeField<Order, User>,
}

impl Order_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.order.reflection), id: viaduct.api.internal.FieldImpl::new("id".to_owned(), viaduct.api.grts.order.reflection), status: viaduct.api.internal.CompositeFieldImpl::new("status".to_owned(), viaduct.api.grts.order.reflection, viaduct.api.grts.order_status.reflection), total: viaduct.api.internal.CompositeFieldImpl::new("total".to_owned(), viaduct.api.grts.order.reflection, viaduct.api.grts.money.reflection), created_at: viaduct.api.internal.FieldImpl::new("createdAt".to_owned(), viaduct.api.grts.order.reflection), updated_at: viaduct.api.internal.FieldImpl::new("updatedAt".to_owned(), viaduct.api.grts.order.reflection), audit_trail: viaduct.api.internal.FieldImpl::new("auditTrail".to_owned(), viaduct.api.grts.order.reflection), buyer: viaduct.api.internal.CompositeFieldImpl::new("buyer".to_owned(), viaduct.api.grts.order.reflection, viaduct.api.grts.user.reflection) }
    }
}
