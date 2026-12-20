//! The page about scopes.
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/scopes.graphqls");
}
use generated::query;

struct OpeningHours;

#[resolver]
impl FieldResolver<query::OpeningHours> for OpeningHours {
    async fn resolve(&self, _: FieldContext<query::OpeningHours>) -> Result<String> {
        Ok("9 to 18".into())
    }
}

struct RevenueToday;

#[resolver]
impl FieldResolver<query::RevenueToday> for RevenueToday {
    async fn resolve(&self, _: FieldContext<query::RevenueToday>) -> Result<i32> {
        Ok(48_200)
    }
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
    let schema = SchemaConfiguration::from_sdl(generated::SDL).with_scopes([website()?, till()?]);
    let modules = load_modules([tenant_module!("shop")?])?;
    CortenQL::builder().with_schema_configuration(schema).with_modules(modules).build().await
}
// ANCHOR_END: service

// ANCHOR: execute
/// Runs a query against the schema of the website.
pub async fn ask_website(service: &CortenQL, query: &str) -> Result<serde_json::Value> {
    let result = service.execute(ExecutionInput::new(query), &website()?.schema_id()).await?;
    Ok(result.to_specification().into())
}
// ANCHOR_END: execute
