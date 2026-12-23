//! The Rust side of the parity app. The Kotlin side in `kotlin/` has the same schema and the same resolvers, and runs on
//! Viaduct. The README says how the two are compared.
mod authors;
mod books;
mod checks;
pub mod compare;
mod connections;
mod features;
mod magazines;
mod mutations;
mod references;
pub mod requests;
mod subqueries;
mod support;
mod values;

use std::collections::HashMap;
use std::sync::atomic::AtomicI32;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql::prelude::*;
use futures_util::StreamExt;
use serde_json::{json, Value};

cortenql::module!(with_fragments);

fn with_fragments(module: cortenql::Tenant) -> cortenql::Tenant {
    module.with_named_fragments(
        "fragment AuthorName on Author { id name }
         fragment AuthorCard on Author { ...AuthorName born displayName(title: \"Prof\") }",
    )
}

/// What belongs to one request.
struct Request {
    viewer: Option<String>,
    /// Whether selective resolvers run again if something needs more. If not, they give everything at once.
    runs_again: bool,
    counter: AtomicI32,
    /// The names that `Mutation.rename` changed.
    names: Mutex<HashMap<String, String>>,
    /// The calls of resolvers.
    log: Mutex<Vec<String>>,
}

/// The app, once for each setting of selective resolvers.
pub struct App {
    once: CortenQL,
    again: CortenQL,
}
impl App {
    /// Builds the app.
    pub async fn new() -> Result<Self> {
        Ok(Self { once: service(false).await?, again: service(true).await? })
    }
    /// Answers one line of a file with requests. The answer has the `response` or the `payloads`, or the `failure` if
    /// there is none, and the `log` of the resolvers.
    pub async fn answer(&self, line: &Value) -> Result<Value> {
        let runs_again = line["runs_again"] == true;
        let request = Arc::new(Request {
            viewer: line["viewer"].as_str().map(str::to_owned),
            runs_again,
            counter: AtomicI32::new(0),
            names: Default::default(),
            log: Default::default(),
        });
        // Cursors in requests are those of Viaduct.
        let query: Vec<_> =
            line["query"].as_str().expect("a request has a query").split('"').map(compare::our_cursor).collect();
        let mut input = ExecutionInput::builder()
            .operation_text(query.join("\""))
            .variables(compare::in_our_words(&line["variables"]).as_object().cloned().unwrap_or_default())
            .request_context(request.clone());
        if let Some(name) = line["operationName"].as_str() {
            input = input.operation_name(name);
        }
        let schema = if line["schema"] == "PUBLIC" { public()? } else { SchemaId::Base };
        let service = if runs_again { &self.again } else { &self.once };
        let answer = async {
            if line["defer"] == true {
                let payloads = service.reactive_execute(input.build()?, &schema).collect::<Vec<_>>().await;
                let payloads = payloads.into_iter().map(|payload| Ok(payload?.to_specification()));
                return Ok(json!({ "payloads": payloads.collect::<Result<Vec<_>>>()? }));
            }
            Ok(json!({ "response": service.execute(input.build()?, &schema).await?.to_specification() }))
        };
        let answer: Result<Result<Value>, _> = tokio::time::timeout(Duration::from_secs(10), answer).await;
        let mut answer = match answer {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => json!({ "failure": error.to_string() }),
            Err(_) => json!({ "failure": "TimeoutException" }),
        };
        answer["log"] = json!(*request.log.lock().expect("no resolver panics while it has the log"));
        Ok(answer)
    }
}

fn public() -> Result<SchemaId> {
    SchemaId::scoped("PUBLIC", ["public".to_owned()])
}

async fn service(runs_again: bool) -> Result<CortenQL> {
    compose([module()])?
        .with_scopes([ScopeConfig::Base, ScopeConfig::scoped("PUBLIC", ["public".to_owned()])?])
        .with_checker_executor_factory(Arc::new(checks::Checks))
        .with_mat_settings(MatSettings { is_enabled: runs_again, ..MatSettings::default() })
        .build()
        .await
}
