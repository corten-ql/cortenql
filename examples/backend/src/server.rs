//! GraphQL over HTTP, the GraphiQL IDE, and a log line for each request.
use cortenql::prelude::*;
use cortenql::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Map, Value};
use tower_http::trace::TraceLayer;

use crate::access::Viewer;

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
        .layer(TraceLayer::new_for_http())
        .with_state(Arc::new(cortenql))
}

/// Executes an operation for the author who sent it.
async fn graphql(State(cortenql): State<Arc<CortenQL>>, headers: HeaderMap, Json(request): Json<Request>) -> Response {
    let mut input =
        ExecutionInput::builder().operation_text(request.query).variables(request.variables.unwrap_or_default());
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    if let Some(viewer) = Viewer::from_headers(&headers) {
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
        storage_key: Some("backend".into()),
    }))
}

/// The files that GraphiQL loads.
async fn resource(uri: Uri) -> Response {
    let Some(content) = graphiql_resource(uri.path()) else { return StatusCode::NOT_FOUND.into_response() };
    let content_type = if uri.path().ends_with(".svg") { "image/svg+xml" } else { "text/javascript" };
    ([(header::CONTENT_TYPE, content_type)], content).into_response()
}
