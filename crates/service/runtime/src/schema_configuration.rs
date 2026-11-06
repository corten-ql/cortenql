use std::collections::BTreeSet;

use apollo_compiler::collections::IndexSet;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_wiring::schema_factory::SchemaFiles;
use vd_service_api::schema_id::{SchemaId, ScopedSchemaId};
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::scoped_schema_builder::{SchemaScopingMode, SchemaView};

/// A schema that clients can use, derived from the full one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScopeConfig {
    /// Everything except tenant-local fields.
    Base,
    /// Only what the selected scopes contain.
    Scoped(ScopedSchemaId),
}
impl ScopeConfig {
    /// Fails if there are no scopes.
    pub fn scoped(
        id: impl Into<String>,
        scope_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, Throwable> {
        Ok(match SchemaId::scoped(id, scope_ids)? {
            SchemaId::Scoped(id) => Self::Scoped(id),
            other => unreachable!("{other} is not scoped"),
        })
    }
    pub fn schema_id(&self) -> SchemaId {
        match self {
            Self::Base => SchemaId::Base,
            Self::Scoped(id) => SchemaId::Scoped(id.clone()),
        }
    }
    pub(crate) fn schema_view(&self) -> Result<SchemaView, Throwable> {
        match self {
            Self::Base => Ok(SchemaView::Base),
            Self::Scoped(id) => SchemaView::scoped(id.scope_ids().iter().cloned()),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum SchemaSource {
    Sdl(String),
    Resources(SchemaFiles),
    Schema(EngineSchema),
}

/// Where the full schema comes from, and which schemas clients can use. Only the base schema, unless
/// [`with_scopes`](Self::with_scopes) says otherwise. The default reads the schema from all resources.
///
/// Scoped schemas from resources can only use the scopes that the application declares in its
/// `scopes.yaml`. Without that file, and for other sources, they can use the scopes that occur in
/// the schema.
///
/// Upstream also has a deprecated way to add prebuilt schemas later.
#[derive(Debug, Clone)]
pub struct SchemaConfiguration {
    pub(crate) source: SchemaSource,
    pub(crate) scopes: IndexSet<ScopeConfig>,
    pub(crate) are_scopes_lazy: bool,
}
impl SchemaConfiguration {
    fn new(source: SchemaSource) -> Self {
        Self { source, scopes: IndexSet::from_iter([ScopeConfig::Base]), are_scopes_lazy: false }
    }
    pub fn from_sdl(sdl: impl Into<String>) -> Self {
        Self::new(SchemaSource::Sdl(sdl.into()))
    }
    pub fn from_resources(files: SchemaFiles) -> Self {
        Self::new(SchemaSource::Resources(files))
    }
    pub fn from_schema(schema: EngineSchema) -> Self {
        Self::new(SchemaSource::Schema(schema))
    }
    /// Exactly these schemas can be used. It can be none.
    pub fn with_scopes(mut self, scopes: impl IntoIterator<Item = ScopeConfig>) -> Self {
        self.scopes = scopes.into_iter().collect();
        self
    }
    /// Builds each of these schemas when it is first used. Their errors are not found at startup then.
    pub fn with_lazy_scopes(mut self) -> Self {
        self.are_scopes_lazy = true;
        self
    }
}
impl Default for SchemaConfiguration {
    fn default() -> Self {
        Self::from_resources(SchemaFiles::default())
    }
}

/// The scopes that occur in a schema.
pub fn scopes_of(schema: &EngineSchema) -> BTreeSet<String> {
    let mut scopes = BTreeSet::new();
    for directive in schema.schema().types.values().flat_map(|ty| ty.directives().get_all("scope")) {
        let Some(to) = directive.specified_argument_by_name("to") else { continue };
        let ids = to.as_list().unwrap_or(std::slice::from_ref(to)).iter().filter_map(|id| id.as_str());
        scopes.extend(ids.filter(|id| *id != "*").map(str::to_owned));
    }
    scopes
}

/// The scopes that can be used are the declared ones, or those that occur in the schema if none are
/// declared. If types only have the scope `*`, none occur, so there can be no scoped schemas.
pub(crate) fn scoping_mode(
    full_schema: &EngineSchema,
    declared_scopes: BTreeSet<String>,
) -> Result<SchemaScopingMode, Throwable> {
    let scopes = if declared_scopes.is_empty() { scopes_of(full_schema) } else { declared_scopes };
    if scopes.is_empty() {
        return Ok(SchemaScopingMode::Unscoped);
    }
    SchemaScopingMode::scope_aware(scopes)
}
