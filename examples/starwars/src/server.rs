//! GraphQL over HTTP with a route for each schema, and the GraphiQL IDE.
use cortenql::prelude::*;
use cortenql::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use std::sync::Arc;

use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Map, Value};

use crate::{create_cortenql, public, public_with_extras};
use filmography::SecurityAccess;

/// What GraphiQL shows at first.
const DEFAULT_QUERY: &str = "query StarWarsCharacters {
  allCharacters(limit: 5) {
    id
    name
    homeworld {
      name
    }
  }
}";

/// Builds the service and the routes: one for each client schema, `/graphiql`, and the files of the IDE.
pub async fn router() -> Result<Router> {
    let cortenql = Arc::new(create_cortenql().await?);
    let graphql = |schema: ScopeConfig| {
        let (cortenql, schema_id) = (cortenql.clone(), schema.schema_id());
        post(move |headers: HeaderMap, Json(request): Json<Map<String, Value>>| async move {
            execute(&cortenql, &schema_id, &headers, request).await
        })
    };
    Ok(Router::new()
        .route("/graphql", graphql(public()?))
        .route("/extras/graphql", graphql(public_with_extras()?))
        .route("/graphiql", get(graphiql))
        .fallback(resource)
        .layer(middleware::from_fn(only_this_computer)))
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

/// Executes the operation of a request against one schema, with the `security-access` header as the request
/// context. The response has the status 400 without a query and 500 if the engine fails.
async fn execute(
    cortenql: &CortenQL,
    schema_id: &SchemaId,
    headers: &HeaderMap,
    mut request: Map<String, Value>,
) -> Response {
    let Some(query) = request.get("query").and_then(Value::as_str) else {
        let errors = json!({ "errors": [{ "message": "Missing 'query' field" }] });
        return (StatusCode::BAD_REQUEST, Json(errors)).into_response();
    };
    let access = headers.get("security-access").and_then(|access| access.to_str().ok());
    let mut input = ExecutionInput::builder()
        .operation_text(query)
        .request_context(Arc::new(SecurityAccess(access.map(str::to_owned))));
    if let Some(name) = request.get("operationName").and_then(Value::as_str) {
        input = input.operation_name(name);
    }
    if let Some(Value::Object(variables)) = request.remove("variables") {
        input = input.variables(variables);
    }
    let result = match input.build() {
        Ok(input) => cortenql.execute(input, schema_id).await,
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

/// The GraphiQL page.
async fn graphiql() -> Html<String> {
    Html(graphiql_html(&GraphiQLHtmlConfig {
        title: "GraphiQL - Star Wars".into(),
        default_query: DEFAULT_QUERY.into(),
        storage_key: Some("starwars".into()),
    }))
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
