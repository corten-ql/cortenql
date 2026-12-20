//! A blog on axum and SQLite. The modules have its schema and resolvers, and this crate runs them.
mod access;
mod config;
mod database;
mod server;
#[cfg(test)]
mod tests;

use std::error::Error;
use std::sync::Arc;

use blog_contract::{database::Database, schema};
use cortenql::prelude::*;
use tracing_subscriber::EnvFilter;

use config::Config;

/// Builds the service from the schema, the modules and the access checks.
async fn create_cortenql(database: Arc<Database>) -> Result<CortenQL> {
    CortenQL::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(schema::SDL))
        .with_modules(load_modules([accounts::module(database.clone())?, posts::module(database)?])?)
        .with_checker_executor_factory(Arc::new(access::checks()))
        .build()
        .await
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=debug".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = Config::from_env()?;
    let database = Arc::new(database::open(&config.database_url).await?);
    let cortenql = create_cortenql(database.clone()).await.map_err(|error| error.to_string())?;
    let listener = tokio::net::TcpListener::bind(config.address).await?;
    tracing::info!("GraphiQL: http://{}/graphiql", listener.local_addr()?);
    axum::serve(listener, server::router(cortenql)).with_graceful_shutdown(shutdown_signal()).await?;

    // All requests are answered by now.
    database.close().await;
    tracing::info!("stopped");
    Ok(())
}

/// Waits for Ctrl+C or, as container platforms send it, SIGTERM.
async fn shutdown_signal() {
    let interrupt = async { tokio::signal::ctrl_c().await.expect("the handler for Ctrl+C can be installed") };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        signal(SignalKind::terminate()).expect("the handler for SIGTERM can be installed").recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}
