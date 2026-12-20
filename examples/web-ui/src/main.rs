//! A list of tasks with a page in the browser. The page gets and changes the tasks with GraphQL.
#[allow(dead_code)]
mod schema {
    cortenql::schema!("schema.graphqls");
}
mod server;
mod tasks;
#[cfg(test)]
mod tests;

use std::error::Error;

use cortenql::prelude::*;

/// Builds the service with some tasks to start with.
async fn create_cortenql() -> Result<CortenQL> {
    compose([tasks::module()?])?.build().await
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let port: u16 = std::env::args().nth(1).map_or(Ok(8080), |port| port.parse())?;
    let cortenql = create_cortenql().await.map_err(|error| error.to_string())?;
    // Only reachable from this computer.
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("Tasks:    http://localhost:{port}");
    println!("GraphiQL: http://localhost:{port}/graphiql");
    Ok(axum::serve(listener, server::router(cortenql)).await?)
}
