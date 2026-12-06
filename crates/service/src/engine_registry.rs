use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use log::info;
use viaduct_engine::api::engine::Engine;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::schema_id::SchemaId;
use viaduct_errors::throwable::Throwable;

use crate::schema_registry::{Lazy, SchemaNotFoundException, SchemaRegistry};

/// The ID of the full schema. Clients can not use it.
pub const INTERNAL_FULL_SCHEMA: SchemaId = SchemaId::Internal("INTERNAL_FULL_SCHEMA");

type CreateEngine = Box<dyn Fn(&SchemaId, EngineSchema) -> Arc<dyn Engine> + Send + Sync>;

/// One engine for each schema, created when it is first used.
pub struct EngineRegistry {
    schemas: Arc<SchemaRegistry>,
    create_engine: CreateEngine,
    engines: IndexMap<SchemaId, Lazy<Arc<dyn Engine>>>,
    full_schema_engine: Lazy<Arc<dyn Engine>>,
}
impl EngineRegistry {
    pub fn new(
        schemas: Arc<SchemaRegistry>,
        create_engine: impl Fn(&SchemaId, EngineSchema) -> Arc<dyn Engine> + Send + Sync + 'static,
    ) -> Self {
        Self {
            engines: schemas.schema_ids().map(|id| (id.clone(), Lazy::default())).collect(),
            schemas,
            create_engine: Box::new(create_engine),
            full_schema_engine: Lazy::default(),
        }
    }
    pub fn schemas(&self) -> &Arc<SchemaRegistry> {
        &self.schemas
    }

    /// Fails with a [`SchemaNotFoundException`] if there is no such schema.
    pub fn engine(&self, id: &SchemaId) -> Result<Arc<dyn Engine>, Throwable> {
        let engine = self.engines.get(id).ok_or_else(|| SchemaNotFoundException(id.clone()))?;
        engine.get_or_create(|| {
            info!("Initializing engine for schema ID {id}");
            Ok((self.create_engine)(id, self.schemas.schema(id)?))
        })
    }

    /// For requests of the service itself, which can use tenant-local fields.
    pub fn full_schema_engine(&self) -> Result<Arc<dyn Engine>, Throwable> {
        self.full_schema_engine.get_or_create(|| {
            info!("Initializing full-schema engine");
            Ok((self.create_engine)(&INTERNAL_FULL_SCHEMA, (**self.schemas.full_schema()).clone()))
        })
    }
}
