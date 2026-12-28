//! Describes a resolver to instrumentation, error reporting and attribution.
use crate::api::caller::Caller;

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
    /// From the module this resolver belongs to, if available.
    pub module_metadata: Option<ModuleMetadata>,
}
impl ResolverMetadata {
    /// The metadata of a resolver.
    pub fn new(name: impl Into<String>, resolver_type: ResolverType, module_metadata: Option<ModuleMetadata>) -> Self {
        Self { name: name.into(), resolver_type, module_metadata }
    }
    /// The resolver as the caller of what it executes. `field_name` is `None` for the resolver of a node type.
    pub(crate) fn caller(&self, type_name: &str, field_name: Option<&str>) -> Caller {
        Caller {
            module_name: self.module_metadata.as_ref().and_then(|module| module.name.clone()),
            type_name: type_name.to_owned(),
            field_name: field_name.map(str::to_owned),
        }
    }
    /// The metadata of a mock resolver.
    #[cfg(test)]
    pub(crate) fn for_mock(name: impl Into<String>) -> Self {
        Self::new(name, ResolverType::Field, None)
    }
}

/// Describes a module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ModuleMetadata {
    /// The name of the module, such as "catalog".
    pub name: Option<String>,
}
