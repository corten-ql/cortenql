//! Describes a resolver to instrumentation, error reporting and attribution.
/// What a resolver resolves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolverType {
    /// Resolves a node by its global ID.
    Node,
    /// Resolves a field of an object type.
    Field,
}

/// Describes a resolver. Executors return it from their `metadata` method.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolverMetadata {
    /// The name of the resolver, which metrics and error reports show.
    pub name: String,
    /// What the resolver resolves.
    pub resolver_type: ResolverType,
    /// From the tenant module this resolver belongs to, if available.
    pub tenant_metadata: Option<TenantModuleMetadata>,
}
impl ResolverMetadata {
    /// The metadata of a resolver.
    pub fn new(
        name: impl Into<String>,
        resolver_type: ResolverType,
        tenant_metadata: Option<TenantModuleMetadata>,
    ) -> Self {
        Self { name: name.into(), resolver_type, tenant_metadata }
    }
    /// The metadata of a mock resolver.
    #[cfg(test)]
    pub(crate) fn for_mock(name: impl Into<String>) -> Self {
        Self::new(name, ResolverType::Field, None)
    }
}

/// Describes a tenant module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct TenantModuleMetadata {
    /// The name of the tenant project, such as "catalog".
    pub name: Option<String>,
}
