//! GraphQL over HTTP with a route for each schema, and the GraphiQL IDE.
use std::sync::Arc;

use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Map, Value};
use viaduct::service::api::execution_input::ExecutionInput;
use viaduct::service::api::schema_id::SchemaId;
use viaduct::service::api::viaduct::Viaduct;
use viaduct::service::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
use viaduct::service::standard_viaduct::StandardViaduct;
use viaduct::tenant_api::Result;

use crate::common::SecurityAccess;
use crate::{create_viaduct, schema_id, ClientSchema, PUBLIC, PUBLIC_WITH_EXTRAS};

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
    let viaduct = Arc::new(create_viaduct().await?);
    let graphql = |schema: ClientSchema| -> Result<_> {
        let (viaduct, schema_id) = (viaduct.clone(), schema_id(schema)?);
        Ok(post(move |headers: HeaderMap, Json(request): Json<Map<String, Value>>| async move {
            execute(&viaduct, &schema_id, &headers, request).await
        }))
    };
    Ok(Router::new()
        .route("/graphql", graphql(PUBLIC)?)
        .route("/extras/graphql", graphql(PUBLIC_WITH_EXTRAS)?)
        .route("/graphiql", get(graphiql))
        .fallback(resource))
}

/// Executes the operation of a request against one schema, with the `security-access` header as the request
/// context. The response has the status 400 without a query and 500 if the engine fails.
async fn execute(
    viaduct: &StandardViaduct,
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
        Ok(input) => viaduct.execute(input, schema_id).await,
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
