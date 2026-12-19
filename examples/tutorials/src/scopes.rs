//! One service with different schemas for different clients. Types and fields with `@scope` are only
//! in the schemas that have this scope.
use schema::*;
use viaduct::service::schema_configuration::{SchemaConfiguration, ScopeConfig};
use viaduct::tenant_api::resolver::FieldResolver;
use viaduct::tenant_api::resolver_context::FieldContext;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::tenant_module::TenantModule;
use viaduct::tenant_runtime::{resolver, tenant_module};

/// The schema of this tutorial.
pub const SCHEMA: &str = include_str!("../schemas/scopes.graphqls");
/// The Rust types that `build.rs` generates for the schema.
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

/// The tenant module of this tutorial.
pub fn module() -> Result<TenantModule> {
    tenant_module!("orders")
}

/// A field with the scope `USER`.
struct MyOrders;
#[resolver]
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

/// A field with the scope `ADMIN`.
struct AllUserData;
#[resolver]
impl FieldResolver<query::AllUserData> for AllUserData {
    async fn resolve(&self, _: FieldContext<query::AllUserData>) -> Result<Vec<String>> {
        Ok(vec!["User: john".into(), "User: jane".into()])
    }
}
