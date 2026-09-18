// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/EngineFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use vd_engine_runtime::query_plan_factory::QueryPlanFactory;

// Kotlin line 16
pub struct EngineFactory {
    full_schema: FullSchema,
    config: EngineConfiguration,
    dispatcher_registry: DispatcherRegistry,
    query_plan_factory: QueryPlanFactory,
    lowered_schemas: Inferred,
// REVIEW excluded engine selector:     pub default_engine_kind: EngineKind,
}

impl EngineFactory {
    pub fn new(full_schema: FullSchema, config: EngineConfiguration, dispatcher_registry: DispatcherRegistry, query_plan_factory: QueryPlanFactory) -> Self {
        Self { full_schema, config, dispatcher_registry, query_plan_factory, lowered_schemas: todo!("derive property at Kotlin line 27"), default_engine_kind: todo!("derive property at Kotlin line 29") }
    }

    pub fn create(&self, schema: EngineSchema, document_provider: PreparsedDocumentProvider) -> Engine { create(self.default_engine_kind, schema, document_provider) }

// REVIEW excluded engine selector:     pub fn create(&self, kind: EngineKind, schema: EngineSchema, document_provider: PreparsedDocumentProvider) -> Engine { todo!("translate WhenExpression at Kotlin line 50") }
}
