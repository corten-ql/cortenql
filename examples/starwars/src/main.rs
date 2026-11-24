//! The Star Wars service of upstream's `demoapps/starwars`: two tenant modules that only know each
//! other through the schema, and two schemas for clients.
mod common;
mod filmography;
#[allow(dead_code)]
mod schema {
    include!(concat!(env!("OUT_DIR"), "/schema.rs"));
}
mod server;
#[cfg(test)]
mod tests;
mod universe;

use std::error::Error;

use vd_engine_runtime::mat::MatSettings;
use vd_service_api::schema_id::SchemaId;
use vd_service_runtime::schema_configuration::{SchemaConfiguration, ScopeConfig};
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_tenant_api::Result;
use vd_tenant_runtime::tenant_module::load_modules;

const SDL: &str = concat!(
    include_str!("../schema/Character.graphqls"),
    include_str!("../schema/Film.graphqls"),
    include_str!("../schema/PageInfo.graphqls"),
    include_str!("../schema/Planet.graphqls"),
    include_str!("../schema/Species.graphqls"),
    include_str!("../schema/Starship.graphqls"),
    include_str!("../schema/Vehicle.graphqls"),
);

/// A schema that clients can use, by its ID and scopes.
type ClientSchema = (&'static str, &'static [&'static str]);
const PUBLIC: ClientSchema = ("publicSchema", &["default"]);
const PUBLIC_WITH_EXTRAS: ClientSchema = ("publicSchemaWithExtras", &["default", "extras"]);

fn schema_id((id, scopes): ClientSchema) -> Result<SchemaId> {
    Ok(ScopeConfig::scoped(id, scopes.iter().copied())?.schema_id())
}

async fn create_viaduct() -> Result<StandardViaduct> {
    let (configs, code) = load_modules([filmography::module()?, universe::module()?])?;
    let mut scopes = vec![];
    for (id, names) in [PUBLIC, PUBLIC_WITH_EXTRAS] {
        scopes.push(ScopeConfig::scoped(id, names.iter().copied())?);
    }
    StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(SDL).with_scopes(scopes))
        .with_code(code)
        .with_module_config_sources(configs)
        // Selective resolvers run again if more of their fields are needed.
        .with_mat_settings(MatSettings { is_enabled: true, ..Default::default() })
        .build()
        .await
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let port: u16 = std::env::args().nth(1).map_or(Ok(8080), |port| port.parse())?;
    let router = server::router().await.map_err(|error| error.to_string())?;
    // Only reachable from this computer.
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("GraphiQL: http://localhost:{port}/graphiql");
    Ok(axum::serve(listener, router).await?)
}
