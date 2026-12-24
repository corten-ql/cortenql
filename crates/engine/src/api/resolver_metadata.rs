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
    pub module_metadata: Option<ModuleMetadata>,
}
impl ResolverMetadata {
    /// The metadata of a resolver of the tenant API.
    pub fn for_modern(
        name: impl Into<String>,
        resolver_type: ResolverType,
        module_metadata: Option<ModuleMetadata>,
    ) -> Self {
        Self { flavor: "modern".into(), name: name.into(), resolver_type, module_metadata }
    }
    /// The metadata of a mock resolver in tests.
    pub fn for_mock(name: impl Into<String>) -> Self {
        Self { flavor: "mock".into(), name: name.into(), resolver_type: ResolverType::Mock, module_metadata: None }
    }
    /// `flavor:name`. Used as a tag in metrics.
    pub fn to_tag_string(&self) -> String {
        format!("{}:{}", self.flavor, self.name)
    }
}

/// Describes a tenant module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ModuleMetadata {
    /// The name of the tenant project, such as "catalog".
    pub name: Option<String>,
}
