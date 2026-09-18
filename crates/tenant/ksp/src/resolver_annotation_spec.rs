// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverAnnotationSpec.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverAnnotationSpec {
    pub fragments: Vec<ResolverFragmentSpec>,
    pub variables: Vec<ResolverVariableSpec>,
    pub metadata: Metadata,
    pub variables_provider_var_names: HashSet<String>,
}

impl ResolverAnnotationSpec {
    pub fn new(fragments: Vec<ResolverFragmentSpec>, variables: Vec<ResolverVariableSpec>, metadata: Metadata, variables_provider_var_names: HashSet<String>) -> Self {
        Self { fragments, variables, metadata, variables_provider_var_names }
    }
}
