//! The page about scopes.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/scopes.graphqls");
}
use generated::query;

#[resolver]
async fn opening_hours(_: FieldContext<query::OpeningHours>) -> FieldResult<query::OpeningHours> {
    Ok("9 to 18".into())
}

#[resolver]
async fn revenue_today(_: FieldContext<query::RevenueToday>) -> FieldResult<query::RevenueToday> {
    Ok(48_200)
}

// ANCHOR: service
/// The schema of the website.
pub fn website() -> Result<ScopeConfig> {
    ScopeConfig::scoped("WEBSITE", ["public"])
}

/// The schema of the till.
pub fn till() -> Result<ScopeConfig> {
    ScopeConfig::scoped("TILL", ["staff"])
}

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let shop = Module::new(generated::SDL, resolvers!("shop")?);
    compose([shop])?.with_scopes([website()?, till()?]).build().await
}
// ANCHOR_END: service

// ANCHOR: execute
/// Runs a query against the schema of the website.
pub async fn ask_website(service: &CortenQL, query: &str) -> Result<serde_json::Value> {
    let result = service.execute(ExecutionInput::new(query), &website()?.schema_id()).await?;
    Ok(result.to_specification().into())
}
// ANCHOR_END: execute
