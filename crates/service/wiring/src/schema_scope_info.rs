use std::collections::BTreeSet;

use vd_service_api::schema_id::SchemaId;
use vd_service_runtime::schema_configuration::ScopeConfig;
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use vd_shared_scoping::schema_scope_definitions::SchemaScopeDefinitions;
use vd_shared_scoping::schema_scoping::SchemaScoping;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_shared_utils::class_loader::ClassLoader;

/// A schema that clients can use.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaScopeInfo(pub(crate) ScopeConfig);
impl SchemaScopeInfo {
    /// Everything except tenant-local fields.
    pub const BASE: Self = Self(ScopeConfig::Base);

    /// Only what these scopes contain. Fails for a blank ID, and if there are no scopes.
    pub fn scoped(
        id: impl Into<String>,
        scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, Throwable> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(IllegalArgumentException("schema id must not be blank".into()).into());
        }
        ScopeConfig::scoped(id, scopes).map(Self)
    }
    /// Requests use this ID to choose the schema.
    pub fn schema_id(&self) -> SchemaId {
        self.0.schema_id()
    }

    /// All scoped schemas that the application declares in its `scopes.yaml`, sorted by ID. This
    /// does not include the base schema. Fails if there is no such file.
    pub fn from_resources(resources: &dyn ClassLoader) -> Result<Vec<Self>, Throwable> {
        Self::declared_in(SchemaScopingManifest::load(resources)?)
    }
    /// Those of [`from_resources`](Self::from_resources) with these IDs. Fails if one is not declared.
    pub fn from_resources_with_ids(
        resources: &dyn ClassLoader,
        ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Vec<Self>, Throwable> {
        Self::select(Self::from_resources(resources)?, ids.into_iter().map(Into::into).collect())
    }

    pub(crate) fn declared_in(scoping: Option<SchemaScoping>) -> Result<Vec<Self>, Throwable> {
        let Some(scoping) = scoping else {
            return Err(IllegalStateException(format!(
                "No schema scope definitions found in the resources at {}. Declare them in this application's {}, or \
                 register views explicitly with ViaductBuilder::with_scoped_schemas.",
                SchemaScopingManifest::RESOURCE_PATH,
                SchemaScopeDefinitions::SOURCE_FILE_NAME
            ))
            .into());
        };
        scoping.scoped_schemas.into_iter().map(|(id, scopes)| Self::scoped(id, scopes)).collect()
    }

    pub(crate) fn select(declared: Vec<Self>, ids: BTreeSet<String>) -> Result<Vec<Self>, Throwable> {
        let declared_ids: Vec<_> = declared.iter().map(|it| it.schema_id().id().to_owned()).collect();
        let undeclared: Vec<_> = ids.iter().filter(|id| !declared_ids.contains(id)).map(String::as_str).collect();
        if !undeclared.is_empty() {
            return Err(IllegalArgumentException(format!(
                "Scoped schema id(s) [{}] are not declared in this application's {}. Declared: [{}].",
                undeclared.join(", "),
                SchemaScopeDefinitions::SOURCE_FILE_NAME,
                declared_ids.join(", ")
            ))
            .into());
        }
        Ok(declared.into_iter().filter(|it| ids.contains(it.schema_id().id())).collect())
    }
}
