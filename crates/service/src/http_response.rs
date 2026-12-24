//! What a web server sends for an operation, without a dependency on a web framework.
use std::fmt;
use std::future::ready;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use cortenql_errors::throwable::Throwable;
use futures_util::stream::{self, BoxStream, Stream, StreamExt};
use serde_json::{Map, Value};

use crate::api::execution_result::ExecutionResult;

/// The boundary is `-`, so each part begins after a line `---`, and the last line is `-----`. The version is that of
/// the format in which deferred parts have an `id`.
const PARTS: &str = "multipart/mixed; boundary=\"-\"; incrementalSpec=v0.2";

/// The response to an operation: its content type, and its body as a stream of text. The status is always 200.
///
/// Made by [`CortenQL::respond`](crate::cortenql::CortenQL::respond). Send each text as soon as the stream gives it.
/// Dropping the response cancels what is left of the execution.
///
/// The stream fails if the engine fails after the response has begun. The server then has to break off the
/// connection, as axum does by itself, so that the client does not take the response for a complete one.
pub struct HttpResponse {
    content_type: &'static str,
    body: BoxStream<'static, io::Result<String>>,
}
impl HttpResponse {
    /// The value of the header `Content-Type`.
    pub fn content_type(&self) -> &'static str {
        self.content_type
    }

    /// A response that is one JSON object.
    pub(crate) fn json(response: &Map<String, Value>) -> Self {
        Self { content_type: "application/json", body: stream::once(ready(to_json(response))).boxed() }
    }

    /// A response in parts, one for each payload of an incremental result.
    ///
    /// The line that ends a part is sent together with it, and not with the next one: a client knows that a part is
    /// complete only when it sees that line.
    pub(crate) fn parts(payloads: BoxStream<'static, Result<ExecutionResult, Throwable>>) -> Self {
        let body = payloads.enumerate().map(|(index, payload)| {
            let payload = payload.map_err(|failure| {
                log::error!("The engine failed after a part of the response was sent: {failure:?}");
                io::Error::other(failure.to_string())
            })?;
            let start = if index == 0 { "---" } else { "" };
            let end = if has_next(&payload) { "---" } else { "-----\r\n" };
            let json = to_json(&payload.to_specification())?;
            Ok(format!("{start}\r\nContent-Type: application/json; charset=utf-8\r\n\r\n{json}\r\n{end}"))
        });
        Self { content_type: PARTS, body: body.boxed() }
    }
}
impl Stream for HttpResponse {
    type Item = io::Result<String>;
    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.body.poll_next_unpin(context)
    }
}
impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpResponse").field("content_type", &self.content_type).finish_non_exhaustive()
    }
}

/// Whether more payloads follow this one.
fn has_next(payload: &ExecutionResult) -> bool {
    match payload {
        ExecutionResult::Standard(_) => false,
        ExecutionResult::Initial(result) => result.has_next(),
        ExecutionResult::Update(result) => result.has_next(),
    }
}

fn to_json(response: &Map<String, Value>) -> io::Result<String> {
    Ok(serde_json::to_string(response)?)
}

/// Whether a client that sends this header `Accept` can read the parts.
///
/// A client that names another version of the format could not, and gets one JSON object instead. The same goes for
/// `subscriptionSpec`, which asks for the events of a subscription.
pub(crate) fn accepts_parts(accept: &str) -> bool {
    accept.to_ascii_lowercase().split(',').any(|media_type| {
        let mut parameters = media_type.split(';').map(str::trim);
        parameters.next() == Some("multipart/mixed")
            && parameters.filter_map(|parameter| parameter.split_once('=')).all(|(name, value)| match name {
                "incrementalspec" => value.trim_matches('"') == "v0.2",
                "deferspec" | "subscriptionspec" => false,
                "q" => value.parse::<f32>().is_ok_and(|weight| weight > 0.0),
                _ => true,
            })
    })
}
