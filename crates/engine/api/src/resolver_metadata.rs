use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolverType {
    /// Resolves a node by its global ID.
    Node,
    /// Resolves a field of an object type.
    Field,
    /// Only for tests. Always returns a fixed value.
    Mock,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolverMetadata {
    /// The kind of tenant API, such as "modern".
    pub flavor: String,
    pub name: String,
    pub resolver_type: ResolverType,
    /// From the tenant module this resolver belongs to, if available.
    pub tenant_metadata: Option<TenantModuleMetadata>,
    /// Whether execution is proxied to a remote resolver service.
    pub is_remote: bool,
}
impl ResolverMetadata {
    pub fn for_modern(
        name: impl Into<String>,
        resolver_type: ResolverType,
        tenant_metadata: Option<TenantModuleMetadata>,
    ) -> Self {
        Self { flavor: "modern".into(), name: name.into(), resolver_type, tenant_metadata, is_remote: false }
    }
    pub fn for_mock(name: impl Into<String>) -> Self {
        Self {
            flavor: "mock".into(),
            name: name.into(),
            resolver_type: ResolverType::Mock,
            tenant_metadata: None,
            is_remote: false,
        }
    }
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
impl TenantModuleMetadata {
    pub fn from_map(map: &HashMap<String, String>) -> Self {
        Self { name: map.get("name").cloned() }
    }
}
