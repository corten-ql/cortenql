use std::collections::BTreeSet;
use std::path::PathBuf;

use apollo_compiler::collections::IndexSet;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::schema_id::{SchemaId, ScopedSchemaId};
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::scoped_schema_builder::{SchemaScopingMode, SchemaView};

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
    Files(Vec<PathBuf>),
    Schema(EngineSchema),
}

/// Where the full schema comes from, and which schemas clients can use. Only the base schema, unless
/// [`with_scopes`](Self::with_scopes) says otherwise. Scoped schemas can use the scopes that occur in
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
    /// Reads the SDL from these files.
    pub fn from_files(files: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        Self::new(SchemaSource::Files(files.into_iter().map(Into::into).collect()))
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

/// The scopes that can be used are those that occur in the schema. If types only have the scope `*`,
/// none occur, so there can be no scoped schemas.
pub(crate) fn scoping_mode(full_schema: &EngineSchema) -> Result<SchemaScopingMode, Throwable> {
    let scopes = scopes_of(full_schema);
    if scopes.is_empty() {
        return Ok(SchemaScopingMode::Unscoped);
    }
    SchemaScopingMode::scope_aware(scopes)
}
