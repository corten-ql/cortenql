//! The Star Wars service of upstream's `demoapps/starwars`: two tenant modules that only know each
//! other through the schema, and two schemas for clients.
mod server;
#[cfg(test)]
mod tests;

use std::error::Error;

use cortenql::prelude::*;

/// The schema for clients with the scope `default`, served at `/graphql`.
fn public() -> Result<ScopeConfig> {
    ScopeConfig::scoped("publicSchema", ["default"])
}
/// The schema that also has the scope `extras`, served at `/extras/graphql`.
fn public_with_extras() -> Result<ScopeConfig> {
    ScopeConfig::scoped("publicSchemaWithExtras", ["default", "extras"])
}

/// Builds the service with both modules and both schemas for clients.
async fn create_cortenql() -> Result<CortenQL> {
    compose([filmography::module(), universe::module()])?
        .with_scopes([public()?, public_with_extras()?])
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
