use std::collections::BTreeSet;
use std::fmt;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use apollo_compiler::collections::IndexMap;
use log::info;
use vd_engine_api::engine_schema::{EngineSchema, FullSchema};
use vd_engine_wiring::schema_factory;
use vd_service_api::schema_id::SchemaId;
use vd_shared_errors::throwable::{Throwable, ViaductException};
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_shared_utils::class_loader::ClassLoader;

use crate::schema_configuration::{scoping_mode, SchemaConfiguration, SchemaSource, ScopeConfig};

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
impl ViaductException for SchemaNotFoundException {}

/// A value that is created when it is first needed. If that fails, the next one tries again.
pub(crate) struct Lazy<T>(Mutex<Option<T>>);
impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}
impl<T: Clone> Lazy<T> {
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
    full_schema: FullSchema,
    schemas: IndexMap<SchemaId, (ScopeConfig, Lazy<EngineSchema>)>,
    /// Has the declared scopes, if they are needed.
    scope_resources: Option<Arc<dyn ClassLoader>>,
}
impl SchemaRegistry {
    /// The resources are only used if the configuration is for resources.
    pub fn new(configuration: &SchemaConfiguration, resources: &Arc<dyn ClassLoader>) -> Result<Self, Throwable> {
        let start = Instant::now();
        let full_schema = match &configuration.source {
            SchemaSource::Sdl(sdl) => schema_factory::from_sdl(sdl)?,
            SchemaSource::Resources(files) => schema_factory::from_resources(files, resources.clone())?,
            SchemaSource::Schema(schema) => schema.clone(),
        };
        info!("Full schema built in {} ms.", start.elapsed().as_millis());

        let scopes = &configuration.scopes;
        let has_declared_scopes = matches!(configuration.source, SchemaSource::Resources(_))
            && scopes.iter().any(|scope| matches!(scope, ScopeConfig::Scoped(_)));
        let registry = Self {
            full_schema: full_schema.into(),
            schemas: scopes.iter().map(|scope| (scope.schema_id(), (scope.clone(), Lazy::default()))).collect(),
            scope_resources: has_declared_scopes.then(|| resources.clone()),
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

    fn build_all(&self) -> Result<(), Throwable> {
        let next = AtomicUsize::new(0);
        let build = || {
            while let Some((id, _)) = self.schemas.get_index(next.fetch_add(1, Ordering::Relaxed)) {
                self.schema(id)?;
            }
            Ok(())
        };
        thread::scope(|scope| {
            let workers: Vec<_> = (0..self.schemas.len().min(WORKERS)).map(|_| scope.spawn(&build)).collect();
            workers.into_iter().try_for_each(|worker| worker.join().unwrap_or_else(|panic| resume_unwind(panic)))
        })
    }

    /// What requests are executed against. Unlike [`SchemaId::Base`], it has the tenant-local fields.
    pub fn full_schema(&self) -> &FullSchema {
        &self.full_schema
    }
    pub fn schema_ids(&self) -> impl Iterator<Item = &SchemaId> {
        self.schemas.keys()
    }

    /// Fails with a [`SchemaNotFoundException`] if there is no such schema.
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

    fn build(&self, scope: &ScopeConfig) -> Result<EngineSchema, Throwable> {
        let full_schema = self.full_schema.schema();
        let mode = scoping_mode(&self.full_schema, self.declared_scopes()?)?;
        let builder = ScopedSchemaBuilder::new(full_schema.clone(), mode);
        let schema = builder.build(&scope.schema_view()?)?.filtered;
        Ok(if schema.same(full_schema) { (*self.full_schema).clone() } else { EngineSchema::new(schema) })
    }

    fn declared_scopes(&self) -> Result<BTreeSet<String>, Throwable> {
        let Some(resources) = &self.scope_resources else { return Ok(BTreeSet::new()) };
        Ok(SchemaScopingManifest::load(&**resources)?.map(|scoping| scoping.scope_universe).unwrap_or_default())
    }
}
