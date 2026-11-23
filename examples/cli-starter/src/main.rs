//! Runs a query and prints the result, or serves GraphQL over HTTP. Upstream: `demoapps/cli-starter`,
//! which has no server.
mod database;
mod resolvers;
#[allow(dead_code)]
mod schema {
    include!(concat!(env!("OUT_DIR"), "/schema.rs"));
}
mod server;
#[cfg(test)]
mod tests;

use std::error::Error;

use serde_json::{Map, Value};
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_tenant_api::Result;
use vd_tenant_runtime::tenant_module::load_modules;

const DEFAULT_PORT: &str = "8080";

async fn create_viaduct() -> Result<StandardViaduct> {
    let (configs, code) = load_modules([resolvers::module()?])?;
    let schema = SchemaConfiguration::from_sdl(include_str!("../schema.graphqls"));
    let builder = StandardViaduct::builder().with_schema_configuration(schema);
    builder.with_code(code).with_module_config_sources(configs).build().await
}

async fn run(viaduct: &StandardViaduct, query: &str) -> Result<Map<String, Value>> {
    let result = viaduct.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    Ok(result.to_specification())
}

async fn serve(port: &str) -> std::result::Result<(), Box<dyn Error>> {
    let router = server::router(create_viaduct().await.map_err(|error| error.to_string())?);
    // Only reachable from this computer.
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port.parse::<u16>()?)).await?;
    println!("GraphiQL: http://localhost:{port}/graphiql");
    println!("GraphQL:  http://localhost:{port}/graphql");
    Ok(axum::serve(listener, router).await?)
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["serve"] => serve(DEFAULT_PORT).await,
        ["serve", port] => serve(port).await,
        [] | [_] => {
            let query = arguments.first().map_or("{ greeting }", String::as_str);
            let viaduct = create_viaduct().await.map_err(|error| error.to_string())?;
            let result = run(&viaduct, query).await.map_err(|error| error.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result)?);
            Ok(())
        }
        _ => Err("usage: cli_starter [QUERY | serve [PORT]]".into()),
    }
}
