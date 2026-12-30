//! [`SchemaRegistry`]: the full schema of a service and the schemas for clients that are derived from it.
use std::fmt;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::schema_id::SchemaId;
use crate::wiring::schema_factory;
use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::Error;
use cortenql_errors::errors_for_clients;
use cortenql_graphql::schema::validation::default_schema_validator::check_schema;
use cortenql_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use log::info;

use crate::wiring::schema_configuration::{scoping_mode, SchemaConfiguration, SchemaSource, ScopeConfig};

/// How many threads build the schemas for clients at startup.
const WORKERS: usize = 4;

/// The request is for a schema that the service does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaNotFoundError(pub SchemaId);
impl fmt::Display for SchemaNotFoundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No schema registered for schema ID: {}", self.0)
    }
}
errors_for_clients!(SchemaNotFoundError);

/// A value that is created when it is first needed. If that fails, the next one tries again.
struct Lazy<T> {
    value: Mutex<Option<T>>,
}
impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Self { value: Mutex::new(None) }
    }
}
impl<T: Clone> Lazy<T> {
    /// The value, created by `create` at the first call. Callers at the same time wait, so it is created once.
    fn get_or_create(&self, create: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
        // After a panic there is no value, so it is tried again too.
        let mut value = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(value) = &*value {
            return Ok(value.clone());
        }
        Ok(value.insert(create()?).clone())
    }
}

/// The schemas of a service. They are expensive to create, so a service that only has new code can
/// reuse those of the old one.
pub struct SchemaRegistry {
    /// The schema with everything, which resolvers use and requests are executed against. Unlike [`SchemaId::Base`], it
    /// has the inaccessible fields.
    pub full_schema: FullSchema,
    /// The schemas for clients by ID, each built at most once.
    schemas: IndexMap<SchemaId, ClientSchema>,
}
struct ClientSchema {
    scope: ScopeConfig,
    schema: Lazy<EngineSchema>,
}
impl ClientSchema {
    fn built(schema: EngineSchema) -> Self {
        Self { scope: ScopeConfig::Base, schema: Lazy { value: Mutex::new(Some(schema)) } }
    }
    fn new(scope: &ScopeConfig) -> Self {
        Self { scope: scope.clone(), schema: Lazy::default() }
    }
}
impl SchemaRegistry {
    /// Reads and builds the full schema, and the schemas for clients unless they are lazy.
    ///
    /// Fails if the SDL can not be read, is invalid or breaks a rule of [`check_schema`], or if a schema for clients
    /// can not be built.
    pub fn new(configuration: &SchemaConfiguration) -> Result<Self, Error> {
        let start = Instant::now();
        let full_schema = match &configuration.source {
            SchemaSource::Sdl(sdl) => schema_factory::from_sdl(sdl)?,
            SchemaSource::Files(files) => schema_factory::from_files(files)?,
            SchemaSource::Schema(schema) => schema.clone(),
        };
        check_schema(full_schema.schema())?;
        info!("Full schema built in {} ms.", start.elapsed().as_millis());

        let scopes = &configuration.scopes;
        let registry = Self {
            full_schema: full_schema.into(),
            schemas: scopes.iter().map(|scope| (scope.schema_id(), ClientSchema::new(scope))).collect(),
        };
        if !configuration.are_scopes_lazy {
            registry.create_client_schemas()?;
        }
        info!(
            "Schemas initialized in {} ms, with {} for clients ({}).",
            start.elapsed().as_millis(),
            scopes.len(),
            if configuration.are_scopes_lazy { "lazy" } else { "eager" },
        );
        Ok(registry)
    }

    /// The schemas of a service whose clients see `base`, for programs that derive this schema themselves. It is not
    /// checked whether it is a part of the full schema.
    pub fn with_base(full_schema: FullSchema, base: EngineSchema) -> Self {
        Self { full_schema, schemas: IndexMap::from_iter([(SchemaId::Base, ClientSchema::built(base))]) }
    }

    /// Creates every schema for clients, on a few threads. Returns the first error; a panic of a worker continues
    /// on the caller.
    fn create_client_schemas(&self) -> Result<(), Error> {
        let next = AtomicUsize::new(0);
        let create = || {
            while let Some((id, _)) = self.schemas.get_index(next.fetch_add(1, Ordering::Relaxed)) {
                self.schema(id)?;
            }
            Ok(())
        };
        thread::scope(|scope| {
            let workers: Vec<_> = (0..self.schemas.len().min(WORKERS)).map(|_| scope.spawn(create)).collect();
            workers.into_iter().try_for_each(|worker| worker.join().unwrap_or_else(|panic| resume_unwind(panic)))
        })
    }

    /// The IDs of the schemas that clients can use, in the order they were configured.
    pub fn schema_ids(&self) -> impl Iterator<Item = &SchemaId> {
        self.schemas.keys()
    }

    /// The schema with this ID, built at the first call if it is lazy. [`SchemaId::Full`] is always there.
    ///
    /// Fails with a [`SchemaNotFoundError`] if there is no such schema, and with the error of building it.
    pub fn schema(&self, id: &SchemaId) -> Result<EngineSchema, Error> {
        if *id == SchemaId::Full {
            return Ok((*self.full_schema).clone());
        }
        let ClientSchema { scope, schema } = self.schemas.get(id).ok_or_else(|| SchemaNotFoundError(id.clone()))?;
        schema.get_or_create(|| {
            let start = Instant::now();
            let schema = self.derive_client_schema(scope)?;
            info!("Schema for schema ID {id} built in {} ms.", start.elapsed().as_millis());
            Ok(schema)
        })
    }

    /// Derives the schema of a scope from the full schema. If nothing is left out, it is the full schema itself.
    fn derive_client_schema(&self, scope: &ScopeConfig) -> Result<EngineSchema, Error> {
        let full_schema = self.full_schema.schema();
        let mode = scoping_mode(&self.full_schema)?;
        let builder = ScopedSchemaBuilder::new(full_schema.clone(), mode);
        let schema = builder.build(&scope.schema_view()?)?;
        Ok(if schema.same(full_schema) { (*self.full_schema).clone() } else { EngineSchema::new(schema) })
    }
}
