//! Creates engines. The service creates one factory, and with it an engine for every schema of a scope.
//!
//! All engines of a factory share the full schema, the resolvers and the cache of query plans.
use std::sync::Arc;

use crate::api::engine::Engine;
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::runtime::query_plan::cached::{CachedQueryPlanFactory, DEFAULT_MAXIMUM_SIZE};
use crate::runtime::query_plan::factory::QueryPlanFactory;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::wiring::document_provider::{NoOpPreparsedDocumentProvider, PreparsedDocumentProvider};
use crate::wiring::engine_configuration::EngineConfiguration;
use crate::wiring::engine_impl::EngineImpl;

/// Creates the engines of a service, one for each schema that clients can see.
pub struct EngineFactory {
    /// The schema that requests are executed against.
    full_schema: FullSchema,
    /// The settings and hooks that every engine gets.
    config: EngineConfiguration,
    /// The resolvers and checkers of all modules.
    dispatcher_registry: Arc<DispatcherRegistry>,
    /// Caches plans. Shared by the engines, since all of them plan against the full schema.
    query_plan_factory: Arc<dyn QueryPlanFactory>,
}
impl EngineFactory {
    /// The full schema is the one that requests are executed against. It has everything, also what
    /// tenants hide from others.
    pub fn new(
        full_schema: FullSchema,
        config: EngineConfiguration,
        dispatcher_registry: Arc<DispatcherRegistry>,
    ) -> Self {
        let plan_factory = CachedQueryPlanFactory::new(config.meter_registry.clone(), DEFAULT_MAXIMUM_SIZE);
        Self { full_schema, config, dispatcher_registry, query_plan_factory: Arc::new(plan_factory) }
    }

    /// `schema` is the one that clients see. Requests are validated against it, and answers about
    /// the schema come from it.
    pub fn create(&self, schema: EngineSchema) -> Arc<dyn Engine> {
        self.create_with_document_provider(schema, Arc::new(NoOpPreparsedDocumentProvider))
    }
    /// Like [`create`](Self::create), with a provider that can keep parsed and validated documents.
    /// The provider must not be shared with an engine for another schema.
    pub fn create_with_document_provider(
        &self,
        schema: EngineSchema,
        document_provider: Arc<dyn PreparsedDocumentProvider>,
    ) -> Arc<dyn Engine> {
        Arc::new(EngineImpl::new(
            self.config.clone(),
            self.dispatcher_registry.clone(),
            schema,
            document_provider,
            self.full_schema.clone(),
            self.query_plan_factory.clone(),
        ))
    }
}
