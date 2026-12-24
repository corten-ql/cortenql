//! The page about instrumentation.
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/instrumentation.graphqls");
}
use generated::query;

#[resolver]
async fn opening_hours(_: FieldContext<query::OpeningHours>) -> FieldResult<query::OpeningHours> {
    Ok("9 to 18".into())
}

#[resolver]
async fn next_reading(_: FieldContext<query::NextReading>) -> FieldResult<query::NextReading> {
    Err(Throwable::message("The calendar is down"))
}

/// Stands for a system that collects logs.
pub type Log = Arc<Mutex<Vec<String>>>;

// ANCHOR: instrumentation
use cortenql::engine::api::engine_value::EngineValue;
use cortenql::engine::runtime::instrumentation::{Call, Instrumentation, ResolverCall};

/// Writes a line for every call of a resolver.
struct LogResolvers(Log);

impl Instrumentation for LogResolvers {
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        Box::pin(async move {
            let result = call.await;
            let outcome = if result.is_ok() { "ok" } else { "failed" };
            self.0.lock().unwrap().push(format!("{} {outcome}", resolver.metadata.name));
            result
        })
    }
    fn observes_fields(&self) -> bool {
        false
    }
}
// ANCHOR_END: instrumentation

// ANCHOR: service
use cortenql::engine::api::error_reporter::Metadata;

/// The service of this page with this log.
pub async fn service(log: Log) -> Result<CortenQL> {
    let errors = log.clone();
    let report = move |error: &Throwable, _message: &str, metadata: &Metadata| {
        let field = metadata.field_name.as_deref().unwrap_or("?");
        errors.lock().unwrap().push(format!("error in {field}: {error}"));
    };
    compose([Module::new(generated::SDL, resolvers!("shop")?)])?
        .with_instrumentation(Arc::new(LogResolvers(log)))
        .with_resolver_error_reporter(Arc::new(report))
        .build()
        .await
}
// ANCHOR_END: service
