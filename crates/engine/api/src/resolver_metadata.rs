// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ResolverMetadata.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolverType {
    NODE,
    FIELD,
    MOCK
}

// Kotlin line 18
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverMetadata {
    pub flavor: String,
    pub name: String,
    pub resolver_type: ResolverType,
    pub tenant_metadata: Option<TenantModuleMetadata>,
    pub is_remote: bool,
    tag_string: String,
}

impl ResolverMetadata {
    pub fn new(flavor: String, name: String, resolver_type: ResolverType, tenant_metadata: Option<TenantModuleMetadata>, is_remote: bool) -> Self {
        Self { flavor, name, resolver_type, tenant_metadata, is_remote, tag_string: format!("{}:{}", flavor, name) }
    }

    pub fn to_tag_string(&self) -> String { self.tag_string }
}

pub struct ResolverMetadata_Companion {

}

impl ResolverMetadata_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn for_modern(&self, name: String, resolver_type: ResolverType, tenant_metadata: Option<TenantModuleMetadata>) -> ResolverMetadata { ResolverMetadata::new("modern".to_owned(), name, resolver_type, tenant_metadata) }

    pub fn for_mock(&self, name: String) -> ResolverMetadata { ResolverMetadata::new("mock".to_owned(), name, ResolverType::mock) }
}
