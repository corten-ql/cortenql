//! The Star Wars service of upstream's `demoapps/starwars`: two tenant modules that only know each
//! other through the schema, and two schemas for clients.
mod server;
#[cfg(test)]
mod tests;

use std::error::Error;

use starwars_contract::schema::SDL;
use viaduct::prelude::*;

/// A schema that clients can use, by its ID and scopes.
type ClientSchema = (&'static str, &'static [&'static str]);
/// The schema with the scope `default`, served at `/graphql`.
const PUBLIC: ClientSchema = ("publicSchema", &["default"]);
/// The schema that also has the scope `extras`, served at `/extras/graphql`.
const PUBLIC_WITH_EXTRAS: ClientSchema = ("publicSchemaWithExtras", &["default", "extras"]);

/// The ID that a request for this schema uses.
fn schema_id((id, scopes): ClientSchema) -> Result<SchemaId> {
    Ok(ScopeConfig::scoped(id, scopes.iter().copied())?.schema_id())
}

/// Builds the service with both client schemas and both tenant modules.
async fn create_viaduct() -> Result<StandardViaduct> {
    let mut scopes = vec![];
    for (id, names) in [PUBLIC, PUBLIC_WITH_EXTRAS] {
        scopes.push(ScopeConfig::scoped(id, names.iter().copied())?);
    }
    StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(SDL).with_scopes(scopes))
        .with_modules(load_modules([filmography::module()?, universe::module()?])?)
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
