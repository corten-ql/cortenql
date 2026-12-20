//! The page about instrumentation.
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/instrumentation.graphqls");
}
use generated::query;

struct OpeningHours;

#[resolver]
impl FieldResolver<query::OpeningHours> for OpeningHours {
    async fn resolve(&self, _: FieldContext<query::OpeningHours>) -> Result<String> {
        Ok("9 to 18".into())
    }
}

struct NextReading;

#[resolver]
impl FieldResolver<query::NextReading> for NextReading {
    async fn resolve(&self, _: FieldContext<query::NextReading>) -> Result<Option<String>> {
        Err(Throwable::message("The calendar is down"))
    }
}

/// Stands for a system that collects logs.
pub type Log = Arc<Mutex<Vec<String>>>;

// ANCHOR: instrumentation
use cortenql::engine::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, InstrumentExecuteResolverParameters, InstrumentationState, ResolverFunction,
};

/// Writes a line for every call of a resolver.
struct LogResolvers(Log);

impl CortenQLResolverInstrumentation for LogResolvers {
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        parameters: &'a InstrumentExecuteResolverParameters,
        _state: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> ResolverFunction<'a> {
        Box::new(move || {
            Box::pin(async move {
                let result = resolver().await;
                let outcome = if result.is_ok() { "ok" } else { "failed" };
                self.0.lock().unwrap().push(format!("{} {outcome}", parameters.resolver_metadata.name));
                result
            })
        })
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
    compose([Tenant::new(generated::SDL, tenant_module!("shop")?)])?
        .with_resolver_instrumentation(Arc::new(LogResolvers(log)))
        .with_resolver_error_reporter(Arc::new(report))
        .build()
        .await
}
// ANCHOR_END: service
