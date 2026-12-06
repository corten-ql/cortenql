//! One service with different schemas for different clients. Types and fields with `@scope` are only
//! in the schemas that have this scope.
use schema::*;
use viaduct_service::schema_configuration::{SchemaConfiguration, ScopeConfig};
use viaduct_tenant_api::resolver::FieldResolver;
use viaduct_tenant_api::resolver_context::FieldContext;
use viaduct_tenant_api::Result;
use viaduct_tenant_runtime::tenant_module::TenantModule;

pub const SCHEMA: &str = include_str!("../schemas/scopes.graphqls");
pub mod schema {
    include!(concat!(env!("OUT_DIR"), "/scopes.rs"));
}

/// Requests choose one of these schemas with a `SchemaId` that has the same ID and scopes.
pub fn schemas() -> Result<SchemaConfiguration> {
    Ok(SchemaConfiguration::from_sdl(SCHEMA).with_scopes([
        ScopeConfig::scoped("CUSTOMER_API", ["USER"])?,
        ScopeConfig::scoped("ADMIN_API", ["ADMIN"])?,
        ScopeConfig::scoped("INTERNAL_API", ["USER", "ADMIN"])?,
    ]))
}

pub fn module() -> TenantModule {
    TenantModule::new("orders")
        .with_field::<query::MyOrders, _>(MyOrders)
        .with_field::<query::AllUserData, _>(AllUserData)
}

struct MyOrders;
impl FieldResolver<query::MyOrders> for MyOrders {
    async fn resolve(&self, ctx: FieldContext<query::MyOrders>) -> Result<Vec<String>> {
        let orders: &[&str] = match &*ctx.arguments().user_id()? {
            "user-123" => &["Order #1001", "Order #1002"],
            "user-456" => &["Order #2001"],
            _ => &[],
        };
        Ok(orders.iter().map(|order| order.to_string()).collect())
    }
}

struct AllUserData;
impl FieldResolver<query::AllUserData> for AllUserData {
    async fn resolve(&self, _: FieldContext<query::AllUserData>) -> Result<Vec<String>> {
        Ok(vec!["User: john".into(), "User: jane".into()])
    }
}
