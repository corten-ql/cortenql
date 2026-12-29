//! The part about HTTP of the page about `@defer`: the server of `cortenql new`, with `@defer` turned on.
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use cortenql::prelude::*;
use serde_json::{json, Map, Value};

// ANCHOR: imports
use axum::body::Body;
use axum::http::HeaderMap;
use cortenql::OperationResult;
use futures_util::StreamExt;
use std::io;
// ANCHOR_END: imports

/// The body of a GraphQL request over HTTP.
pub struct Request {
    /// The operations.
    pub query: String,
    /// Which operation to run.
    pub operation_name: Option<String>,
    /// The values of the variables.
    pub variables: Option<Map<String, Value>>,
}

/// The function of the server for a body that is not a GraphQL request.
pub fn refuse(error: JsonRejection) -> Response {
    let errors = json!({ "errors": [{ "message": error.body_text() }] });
    (error.status(), Json(errors)).into_response()
}

// ANCHOR: execute
/// Executes the operation of a request.
pub async fn graphql(
    State(cortenql): State<Arc<CortenQL>>,
    headers: HeaderMap, // new
    request: Result<Json<Request>, JsonRejection>,
) -> Response {
    let Json(request) = match request {
        Ok(request) => request,
        Err(error) => return refuse(error),
    };
    let mut input = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text(request.query)
        .variables(request.variables.unwrap_or_default())
        .partial_response(accepts_parts(&headers)); // new
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    let result = match input.build() {
        Ok(input) => cortenql.execute(input).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) if result.is_partial() => send_parts(result), // new
        Ok(result) => Json(result.into_specification()).into_response(),
        Err(error) => {
            eprintln!("{error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
// ANCHOR_END: execute

// ANCHOR: parts
/// Whether the client can read a response in parts. `deferSpec` asks for an older format, which this server does not
/// write.
fn accepts_parts(headers: &HeaderMap) -> bool {
    let accept = headers.get(header::ACCEPT).and_then(|accept| accept.to_str().ok());
    accept.is_some_and(|accept| accept.contains("multipart/mixed") && !accept.contains("deferSpec"))
}

/// Sends each part as soon as it is ready.
fn send_parts(result: OperationResult) -> Response {
    let parts = result.into_payloads().enumerate().map(|(index, payload)| {
        // The status is already sent. An error here breaks off the response, so that the client notices.
        let payload = payload.map_err(|error| io::Error::other(error.to_string()))?;
        let json = Value::Object(payload.to_specification());
        let start = if index == 0 { "---\r\n" } else { "" };
        // The client waits for this line, so it is sent with the part and not with the next one.
        let end = if payload.has_next() { "---" } else { "-----" };
        Ok::<_, io::Error>(format!("{start}Content-Type: application/json\r\n\r\n{json}\r\n{end}\r\n"))
    });
    Response::builder()
        .header(header::CONTENT_TYPE, r#"multipart/mixed; boundary="-"; incrementalSpec=v0.2"#)
        .body(Body::from_stream(parts))
        .expect("the header is valid")
}
// ANCHOR_END: parts
