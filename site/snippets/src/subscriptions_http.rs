//! The part about HTTP of the page about subscriptions: the server of `cortenql new`, with events turned on.
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use cortenql::prelude::*;
use serde_json::Value;

use crate::defer_http::{refuse, Request};

// ANCHOR: imports
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use cortenql::OperationResult;
use futures_util::{stream, StreamExt};
use std::io;
// ANCHOR_END: imports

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
    let accept = headers.get(header::ACCEPT).and_then(|accept| accept.to_str().ok()).unwrap_or(""); // new
    let reads_events = accept.contains("text/event-stream"); // new
    let reads_only_events = reads_events && !accept.contains("json"); // new
    let mut input = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text(request.query)
        .variables(request.variables.unwrap_or_default())
        .partial_response(reads_events); // new
    if let Some(name) = request.operation_name {
        input = input.operation_name(name);
    }
    let result = match input.build() {
        Ok(input) => cortenql.execute(input).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) if result.is_subscription() || result.is_partial() || reads_only_events => send_events(result), // new
        Ok(result) => Json(result.into_specification()).into_response(),
        Err(error) => {
            eprintln!("{error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
// ANCHOR_END: execute

// ANCHOR: events
/// Keeps the response open, and sends each result when it is there.
fn send_events(result: OperationResult) -> Response {
    let results = result.into_payloads().map(|result| {
        // An error here breaks off the response, so that the client notices.
        let result = result.map_err(|error| io::Error::other(error.to_string()))?;
        Ok(Event::default().event("next").data(Value::Object(result.into_specification()).to_string()))
    });
    let end = stream::once(async { Ok::<_, io::Error>(Event::default().event("complete")) });
    // Sends an empty message now and then, so that nothing on the way takes the connection for dead.
    Sse::new(results.chain(end)).keep_alive(KeepAlive::default()).into_response()
}
// ANCHOR_END: events
