//! Runs one request of `REQUESTS`, or starts the app. The tracer records what happens between the two marks.
use std::sync::Arc;

use cortenql::prelude::*;
use flow::schema::book;
use futures_util::StreamExt;
use serde_json::json;

/// Name, title, query. The page shows them in this order.
const REQUESTS: [(&str, &str, &str); 12] = [
    ("start", "The app starts", ""),
    ("query", "A query", "{ books(count: 2) { title author { name } } }"),
    ("again", "The same query again", "{ books(count: 2) { title author { name } } }"),
    ("requires", "A resolver that requires other fields", "{ books { label } }"),
    ("inside", "A resolver that runs a query", "{ report(title: \"Today\") }"),
    ("mutation", "A mutation", "mutation { rename(title: \"Persuasion\") { title } }"),
    ("fails", "A resolver that fails", "mutation { rename(title: \"\") { title } }"),
    ("check", "An access check that says no", "{ books { title price } }"),
    ("wrong", "A query that is wrong", "{ books { titel } }"),
    ("defer", "A part that comes later", "{ books { title ... @defer { label } } }"),
    ("subscription", "A subscription", "subscription { readings { title } }"),
    ("schema", "A question about the schema", "{ __type(name: \"Book\") { fields { name } } }"),
];

/// The tracer starts at this function.
#[no_mangle]
#[inline(never)]
extern "C" fn flow_begin() {
    std::hint::black_box(1);
}
/// The tracer ends at this function.
#[no_mangle]
#[inline(never)]
extern "C" fn flow_end() {
    std::hint::black_box(2);
}

async fn start() -> Result<CortenQL> {
    let checks = AccessChecks::new().field(book::Price, |_: &Context| Err(Error::message("Only for the staff")));
    compose([flow::module()])?.with_checker_executor_factory(Arc::new(checks)).build().await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let Some(wanted) = std::env::args().nth(1) else {
        println!("{}", json!(REQUESTS));
        return Ok(());
    };
    let (_, _, query) = REQUESTS.into_iter().find(|(name, ..)| *name == wanted).expect("a name of REQUESTS");
    if query.is_empty() {
        flow_begin();
        start().await?;
        flow_end();
        return Ok(());
    }
    let app = start().await?;
    let input = || ExecutionInput::new(query, SchemaId::Base);
    if wanted == "again" {
        app.execute(input()).await?;
    }
    flow_begin();
    let answers: Vec<_> = if query.contains("@defer") || query.starts_with("subscription") {
        app.execute_stream(input()).map(|answer| answer.map(|answer| answer.to_specification())).collect().await
    } else {
        vec![app.execute(input()).await.map(|answer| answer.to_specification())]
    };
    flow_end();
    println!("{}", json!(answers.into_iter().collect::<Result<Vec<_>>>()?));
    Ok(())
}
