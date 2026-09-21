use std::sync::Arc;

use vd_engine_api::engine::Engine;
use vd_engine_api::engine_schema::{EngineSchema, FullSchema};
use vd_engine_runtime::dispatcher::DispatcherRegistry;
use vd_engine_runtime::query_plan::cached::{CachedQueryPlanFactory, DEFAULT_MAXIMUM_SIZE};
use vd_engine_runtime::query_plan::factory::QueryPlanFactory;

use crate::document_provider::{NoOpPreparsedDocumentProvider, PreparsedDocumentProvider};
use crate::engine_configuration::EngineConfiguration;
use crate::engine_impl::EngineImpl;

/// Creates the engines of a service, one for each schema that clients can see.
pub struct EngineFactory {
    full_schema: FullSchema,
    config: EngineConfiguration,
    dispatcher_registry: Arc<DispatcherRegistry>,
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
    #[must_use]
    pub fn with_query_plan_factory(mut self, query_plan_factory: Arc<dyn QueryPlanFactory>) -> Self {
        self.query_plan_factory = query_plan_factory;
        self
    }

    /// `schema` is the one that clients see. Requests are validated against it, and answers about
    /// the schema come from it.
    pub fn create(&self, schema: EngineSchema) -> Arc<dyn Engine> {
        self.create_with_document_provider(schema, Arc::new(NoOpPreparsedDocumentProvider))
    }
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
