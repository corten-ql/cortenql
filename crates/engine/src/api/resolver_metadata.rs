//! Describes a resolver to instrumentation, error reporting and attribution.
/// What a resolver resolves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolverType {
    /// Resolves a node by its global ID.
    Node,
    /// Resolves a field of an object type.
    Field,
    /// Only for tests. Always returns a fixed value.
    Mock,
}

/// Describes a resolver. Executors return it from their `metadata` method.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolverMetadata {
    /// The kind of tenant API, such as "modern".
    pub flavor: String,
    /// The name of the resolver, which metrics and error reports show.
    pub name: String,
    /// What the resolver resolves.
    pub resolver_type: ResolverType,
    /// From the tenant module this resolver belongs to, if available.
    pub tenant_metadata: Option<TenantModuleMetadata>,
    /// Whether execution is proxied to a remote resolver service.
    pub is_remote: bool,
}
impl ResolverMetadata {
    /// The metadata of a resolver of the tenant API. It is not remote.
    pub fn for_modern(
        name: impl Into<String>,
        resolver_type: ResolverType,
        tenant_metadata: Option<TenantModuleMetadata>,
    ) -> Self {
        Self { flavor: "modern".into(), name: name.into(), resolver_type, tenant_metadata, is_remote: false }
    }
    /// The metadata of a mock resolver in tests.
    pub fn for_mock(name: impl Into<String>) -> Self {
        Self {
            flavor: "mock".into(),
            name: name.into(),
            resolver_type: ResolverType::Mock,
            tenant_metadata: None,
            is_remote: false,
        }
    }
    /// `flavor:name`. Used as a tag in metrics.
    pub fn to_tag_string(&self) -> String {
        format!("{}:{}", self.flavor, self.name)
    }
}

/// Describes a tenant module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct TenantModuleMetadata {
    /// The name of the tenant project, such as "viaduct-data-wishlist".
    pub name: Option<String>,
}
