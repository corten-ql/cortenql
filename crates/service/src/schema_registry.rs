//! [`SchemaRegistry`]: the full schema of a service and the schemas for clients that are derived from it.
use std::fmt;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::engine_schema::{EngineSchema, FullSchema};
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_engine::wiring::schema_factory;
use cortenql_errors::throwable::{CortenQLException, Throwable};
use cortenql_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use log::info;

use crate::schema_configuration::{scoping_mode, SchemaConfiguration, SchemaSource, ScopeConfig};

/// How many threads build the schemas for clients at startup.
const WORKERS: usize = 4;

/// The request is for a schema that the service does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaNotFoundException(pub SchemaId);
impl fmt::Display for SchemaNotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No schema registered for schema ID: {}", self.0)
    }
}
impl std::error::Error for SchemaNotFoundException {}
impl CortenQLException for SchemaNotFoundException {}

/// A value that is created when it is first needed. If that fails, the next one tries again.
pub(crate) struct Lazy<T>(Mutex<Option<T>>);
impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}
impl<T: Clone> Lazy<T> {
    /// The value, created by `create` at the first call. Callers at the same time wait, so it is created once.
    pub(crate) fn get_or_create(&self, create: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
        // After a panic there is no value, so it is tried again too.
        let mut value = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(value) = &*value {
            return Ok(value.clone());
        }
        Ok(value.insert(create()?).clone())
    }
}

/// The schemas of a service. They are expensive to create, so a service that only has new code can
/// reuse those of the old one.
pub struct SchemaRegistry {
    /// The schema with everything, which resolvers use.
    full_schema: FullSchema,
    /// The schemas for clients by ID, each built at most once.
    schemas: IndexMap<SchemaId, (ScopeConfig, Lazy<EngineSchema>)>,
}
impl SchemaRegistry {
    /// Reads and builds the full schema, and the schemas for clients unless they are lazy.
    ///
    /// Fails if the SDL can not be read or is invalid, or if a schema for clients can not be built.
    pub fn new(configuration: &SchemaConfiguration) -> Result<Self, Throwable> {
        let start = Instant::now();
        let full_schema = match &configuration.source {
            SchemaSource::Sdl(sdl) => schema_factory::from_sdl(sdl)?,
            SchemaSource::Files(files) => schema_factory::from_files(files)?,
            SchemaSource::Schema(schema) => schema.clone(),
        };
        info!("Full schema built in {} ms.", start.elapsed().as_millis());

        let scopes = &configuration.scopes;
        let registry = Self {
            full_schema: full_schema.into(),
            schemas: scopes.iter().map(|scope| (scope.schema_id(), (scope.clone(), Lazy::default()))).collect(),
        };
        if !configuration.are_scopes_lazy {
            registry.build_all()?;
        }
        info!(
            "Schemas initialized in {} ms, with {} for clients ({}).",
            start.elapsed().as_millis(),
            scopes.len(),
            if configuration.are_scopes_lazy { "lazy" } else { "eager" },
        );
        Ok(registry)
    }

    /// Builds every schema for clients on a few threads. Returns the first error; a panic of a worker continues
    /// on the caller.
    fn build_all(&self) -> Result<(), Throwable> {
        let next = AtomicUsize::new(0);
        let build = || {
            while let Some((id, _)) = self.schemas.get_index(next.fetch_add(1, Ordering::Relaxed)) {
                self.schema(id)?;
            }
            Ok(())
        };
        thread::scope(|scope| {
            let workers: Vec<_> = (0..self.schemas.len().min(WORKERS)).map(|_| scope.spawn(build)).collect();
            workers.into_iter().try_for_each(|worker| worker.join().unwrap_or_else(|panic| resume_unwind(panic)))
        })
    }

    /// What requests are executed against. Unlike [`SchemaId::Base`], it has the tenant-local fields.
    pub fn full_schema(&self) -> &FullSchema {
        &self.full_schema
    }
    /// The IDs of the schemas that clients can use, in the order they were configured.
    pub fn schema_ids(&self) -> impl Iterator<Item = &SchemaId> {
        self.schemas.keys()
    }

    /// The schema with this ID, built at the first call if it is lazy.
    ///
    /// Fails with a [`SchemaNotFoundException`] if there is no such schema, and with the error of building it.
    pub fn schema(&self, id: &SchemaId) -> Result<EngineSchema, Throwable> {
        let (scope, schema) = self.schemas.get(id).ok_or_else(|| SchemaNotFoundException(id.clone()))?;
        schema.get_or_create(|| {
            let start = Instant::now();
            let schema = self.build(scope)?;
            info!("Schema for schema ID {id} built in {} ms.", start.elapsed().as_millis());
            Ok(schema)
        })
    }

    /// The base schema, also if clients can not use it.
    pub(crate) fn base_schema(&self) -> Result<EngineSchema, Throwable> {
        match self.schemas.contains_key(&SchemaId::Base) {
            true => self.schema(&SchemaId::Base),
            false => self.build(&ScopeConfig::Base),
        }
    }

    /// Derives the schema of a scope from the full schema. If nothing is left out, it is the full schema itself.
    fn build(&self, scope: &ScopeConfig) -> Result<EngineSchema, Throwable> {
        let full_schema = self.full_schema.schema();
        let mode = scoping_mode(&self.full_schema)?;
        let builder = ScopedSchemaBuilder::new(full_schema.clone(), mode);
        let schema = builder.build(&scope.schema_view()?)?.filtered;
        Ok(if schema.same(full_schema) { (*self.full_schema).clone() } else { EngineSchema::new(schema) })
    }
}
