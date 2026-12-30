//! [`SchemaConfiguration`]: where the full schema comes from, and which schemas clients can use.
use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::api::engine_schema::EngineSchema;
use crate::api::schema_id::{SchemaId, ScopedSchemaId};
use apollo_compiler::collections::IndexSet;
use cortenql_errors::error::Error;
use cortenql_graphql::scoped_schema_builder::{SchemaScopingMode, SchemaView};

/// A schema that clients can use, derived from the full one.
///
/// A request chooses a schema with the `SchemaId` that [`schema_id`](Self::schema_id) returns: `SchemaId::Base`
/// for [`Base`](Self::Base), or `SchemaId::scoped` with the same ID and scopes.
///
/// ```no_run
/// # use cortenql_engine::wiring::schema_configuration::{SchemaConfiguration, ScopeConfig};
/// # const SCHEMA: &str = "";
/// # fn example() -> Result<SchemaConfiguration, cortenql_errors::error::Error> {
/// # Ok(
/// SchemaConfiguration::from_sdl(SCHEMA).with_scopes([
///     ScopeConfig::scoped("CUSTOMER_API", ["USER"])?,
///     ScopeConfig::scoped("ADMIN_API", ["ADMIN"])?,
///     ScopeConfig::scoped("INTERNAL_API", ["USER", "ADMIN"])?,
/// ])
/// # )
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScopeConfig {
    /// Everything except inaccessible fields.
    Base,
    /// Only the types and fields whose `@scope` has one of the selected scopes.
    Scoped(ScopedSchemaId),
}
impl ScopeConfig {
    /// A schema with the name `id` that has what belongs to any of `scope_ids`. Fails with an
    /// `InvalidArgumentError` if there are no scopes.
    pub fn scoped(
        id: impl Into<String>,
        scope_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, Error> {
        Ok(match SchemaId::scoped(id, scope_ids)? {
            SchemaId::Scoped(id) => Self::Scoped(id),
            other => unreachable!("{other} is not scoped"),
        })
    }
    /// The ID that requests use to choose this schema.
    pub fn schema_id(&self) -> SchemaId {
        match self {
            Self::Base => SchemaId::Base,
            Self::Scoped(id) => SchemaId::Scoped(id.clone()),
        }
    }
    /// What the builder of scoped schemas keeps for this schema.
    pub(crate) fn schema_view(&self) -> Result<SchemaView, Error> {
        match self {
            Self::Base => Ok(SchemaView::Base),
            Self::Scoped(id) => SchemaView::scoped(id.scope_ids().iter().cloned()),
        }
    }
}

/// Where the full schema comes from.
#[derive(Debug, Clone)]
pub(crate) enum SchemaSource {
    /// The SDL as text.
    Sdl(String),
    /// Files with SDL, read when the service is built.
    Files(Vec<PathBuf>),
    /// A schema that is already built.
    Schema(EngineSchema),
}

/// Where the full schema comes from, and which schemas clients can use.
///
/// The full schema is the SDL of all modules. Resolvers always work on it. Clients get only the base schema,
/// unless [`with_scopes`](Self::with_scopes) says otherwise. Scoped schemas can use the scopes that occur in
/// the schema. The schema is read and built by `CortenQLBuilder::build`, not here.
///
/// Upstream also has a deprecated way to add prebuilt schemas later.
///
/// ```no_run
/// # use cortenql_engine::wiring::schema_configuration::{SchemaConfiguration, ScopeConfig};
/// # const SCHEMA: &str = "";
/// # fn example() -> Result<(), cortenql_errors::error::Error> {
/// // One schema for all clients:
/// let schema = SchemaConfiguration::from_sdl(SCHEMA);
///
/// // Different schemas for different clients:
/// let schema = SchemaConfiguration::from_sdl(SCHEMA).with_scopes([
///     ScopeConfig::scoped("CUSTOMER_API", ["USER"])?,
///     ScopeConfig::scoped("ADMIN_API", ["ADMIN"])?,
/// ]);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct SchemaConfiguration {
    /// Where the full schema comes from.
    pub(crate) source: SchemaSource,
    /// The schemas that clients can use.
    pub(crate) scopes: IndexSet<ScopeConfig>,
    /// Whether the schemas of clients are built at first use instead of at startup.
    pub(crate) are_scopes_lazy: bool,
}
impl SchemaConfiguration {
    /// A configuration with only the base schema for clients, built at startup.
    fn new(source: SchemaSource) -> Self {
        Self { source, scopes: IndexSet::from_iter([ScopeConfig::Base]), are_scopes_lazy: false }
    }
    /// Uses this SDL text as the full schema.
    pub fn from_sdl(sdl: impl Into<String>) -> Self {
        Self::new(SchemaSource::Sdl(sdl.into()))
    }
    /// Reads the SDL of the full schema from these files when the service is built.
    pub fn from_files(files: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        Self::new(SchemaSource::Files(files.into_iter().map(Into::into).collect()))
    }
    /// Uses a schema that is already built as the full schema.
    pub fn from_schema(schema: EngineSchema) -> Self {
        Self::new(SchemaSource::Schema(schema))
    }
    /// Replaces the schemas that clients can use. Without [`ScopeConfig::Base`] in the list there is no base schema
    /// for clients, and the list can be empty.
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
/// The scopes named by `@scope(to: ...)` on the types of a schema, without `*`.
pub fn scopes_of(schema: &EngineSchema) -> BTreeSet<String> {
    let mut scopes = BTreeSet::new();
    for directive in
        schema.schema().types.values().flat_map(|type_definition| type_definition.directives().get_all("scope"))
    {
        let Some(to) = directive.specified_argument_by_name("to") else { continue };
        let ids = to.as_list().unwrap_or(std::slice::from_ref(to)).iter().filter_map(|id| id.as_str());
        scopes.extend(ids.filter(|id| *id != "*").map(str::to_owned));
    }
    scopes
}

/// The scopes that can be used are those that occur in the schema. If types only have the scope `*`,
/// none occur, so there can be no scoped schemas.
pub(crate) fn scoping_mode(full_schema: &EngineSchema) -> Result<SchemaScopingMode, Error> {
    let scopes = scopes_of(full_schema);
    if scopes.is_empty() {
        return Ok(SchemaScopingMode::Unscoped);
    }
    SchemaScopingMode::scope_aware(scopes)
}
