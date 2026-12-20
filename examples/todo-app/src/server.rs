//! The page with its files, GraphQL over HTTP, and the GraphiQL IDE.
use cortenql::prelude::*;
use cortenql::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Map, Value};

const JAVASCRIPT: &str = "text/javascript";

/// The body of a GraphQL request over HTTP.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    query: String,
    operation_name: Option<String>,
    variables: Option<Map<String, Value>>,
}

/// The files of the page are part of the program, so it runs from any directory.
pub fn router(cortenql: CortenQL) -> Router {
    let file = |content_type: &'static str, content: &'static str| {
        get(move || async move { ([(header::CONTENT_TYPE, content_type)], content) })
    };
    Router::new()
        .route("/", get(Html(include_str!("../static/index.html"))))
        .route("/app.js", file(JAVASCRIPT, include_str!("../static/app.js")))
        .route("/style.css", file("text/css", include_str!("../static/style.css")))
        .route("/graphql", post(graphql))
        .route("/graphiql", get(|| async { Html(graphiql_html(&GraphiQLHtmlConfig::default())) }))
        .fallback(graphiql_file)
        .with_state(Arc::new(cortenql))
}

/// Executes the operation of a request. The response has the status 500 only if the engine fails.
async fn graphql(State(cortenql): State<Arc<CortenQL>>, Json(request): Json<Request>) -> Response {
    let mut input =
        ExecutionInput::builder().operation_text(request.query).variables(request.variables.unwrap_or_default());
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    let result = match input.build() {
        Ok(input) => cortenql.execute(input, &SchemaId::Base).await,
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
async fn graphiql_file(uri: Uri) -> Response {
    let Some(content) = graphiql_resource(uri.path()) else { return StatusCode::NOT_FOUND.into_response() };
    let content_type = if uri.path().ends_with(".svg") { "image/svg+xml" } else { JAVASCRIPT };
    ([(header::CONTENT_TYPE, content_type)], content).into_response()
}
