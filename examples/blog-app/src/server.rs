//! GraphQL over HTTP, the GraphiQL IDE, and a log line for each request.
use cortenql::prelude::*;
use cortenql::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tower_http::trace::TraceLayer;

use crate::access;

/// What GraphiQL shows at first.
const DEFAULT_QUERY: &str = "{
  posts(first: 3) {
    edges {
      node {
        byline
        comments { text author { name } }
      }
    }
    pageInfo { hasNextPage endCursor }
  }
}";

/// The body of a GraphQL request over HTTP.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    query: String,
    operation_name: Option<String>,
    variables: Option<Map<String, Value>>,
}

pub fn router(cortenql: CortenQL) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/graphiql") }))
        .route("/graphql", post(graphql))
        .route("/graphiql", get(graphiql))
        .fallback(resource)
        .layer(middleware::from_fn(only_this_computer))
        .layer(TraceLayer::new_for_http())
        .with_state(Arc::new(cortenql))
}

/// Refuses requests for any other host. A website can let its own name point to this computer, and could otherwise
/// send queries from the browser of whoever visits it. In production, this is the name of the service.
async fn only_this_computer(request: axum::extract::Request, next: Next) -> Response {
    let host = request.headers().get(header::HOST);
    let host = host.and_then(|host| host.to_str().ok()).unwrap_or_default();
    let name = host.split(':').next().unwrap_or_default();
    if ["localhost", "127.0.0.1"].contains(&name) {
        return next.run(request).await;
    }
    let message = format!("src/server.rs does not allow the host `{name}`");
    let errors = json!({ "errors": [{ "message": message }] });
    (StatusCode::FORBIDDEN, Json(errors)).into_response()
}

/// Executes an operation for the author who sent it.
async fn graphql(State(cortenql): State<Arc<CortenQL>>, headers: HeaderMap, Json(request): Json<Request>) -> Response {
    let mut input =
        ExecutionInput::builder().operation_text(request.query).variables(request.variables.unwrap_or_default());
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    if let Some(viewer) = access::viewer(&headers) {
        input = input.request_context(Arc::new(viewer));
    }
    let result = match input.build() {
        Ok(input) => cortenql.execute(input, &SchemaId::Base).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) => Json(result.to_specification()).into_response(),
        // Invalid queries and failed resolvers are in the result. This is a failure of the engine.
        Err(error) => {
            tracing::error!(%error, "the engine failed");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn graphiql() -> Html<String> {
    Html(graphiql_html(&GraphiQLHtmlConfig {
        title: "GraphiQL - Blog".into(),
        default_query: DEFAULT_QUERY.into(),
        storage_key: Some("blog-app".into()),
    }))
}

/// The files that GraphiQL loads.
async fn resource(uri: Uri) -> Response {
    let Some(content) = graphiql_resource(uri.path()) else { return StatusCode::NOT_FOUND.into_response() };
    let content_type = if uri.path().ends_with(".svg") { "image/svg+xml" } else { "text/javascript" };
    ([(header::CONTENT_TYPE, content_type)], content).into_response()
}
