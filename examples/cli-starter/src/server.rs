//! GraphQL over HTTP, and the GraphiQL IDE.
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Map, Value};
use viaduct::service::api::execution_input::ExecutionInput;
use viaduct::service::api::schema_id::SchemaId;
use viaduct::service::api::viaduct::Viaduct;
use viaduct::service::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use viaduct::service::standard_viaduct::StandardViaduct;

/// The body of a GraphQL request over HTTP.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    query: String,
    operation_name: Option<String>,
    variables: Option<Map<String, Value>>,
}

/// The routes: `/graphql` for operations, `/graphiql` for the IDE, and the files that the IDE loads.
pub fn router(viaduct: StandardViaduct) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/graphiql") }))
        .route("/graphql", post(graphql))
        .route("/graphiql", get(|| async { Html(graphiql_html(&GraphiQLHtmlConfig::default())) }))
        .fallback(resource)
        .with_state(Arc::new(viaduct))
}

/// Executes the operation of a request against the base schema. The response has the status 500 only if the
/// engine fails.
async fn graphql(State(viaduct): State<Arc<StandardViaduct>>, Json(request): Json<Request>) -> Response {
    let mut input =
        ExecutionInput::builder().operation_text(request.query).variables(request.variables.unwrap_or_default());
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    let result = match input.build() {
        Ok(input) => viaduct.execute(input, &SchemaId::Base).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) => Json(result.to_specification()).into_response(),
        // Invalid queries and failed resolvers are in the result. This is a failure of the engine.
        Err(error) => {
            eprintln!("{error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// The files that GraphiQL loads.
async fn resource(uri: Uri) -> Response {
    let Some(content) = graphiql_resource(uri.path()) else { return StatusCode::NOT_FOUND.into_response() };
    let content_type = match uri.path().rsplit('.').next() {
        Some("ico") => "image/x-icon",
        Some("svg") => "image/svg+xml",
        _ => "text/javascript",
    };
    ([(header::CONTENT_TYPE, content_type)], content).into_response()
}
