// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/internal/VariablesProviderInfo.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider::VariablesProvider;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct VariablesProviderInfo {
    pub variables: HashSet<String>,
    pub provider: Provider<VariablesProvider<KotlinAny>>,
}

impl VariablesProviderInfo {
    pub fn new(variables: HashSet<String>, provider: Provider<VariablesProvider<KotlinAny>>) -> Self {
        Self { variables, provider }
    }
}

pub struct VariablesProviderInfo_Companion {

}

impl VariablesProviderInfo_Companion {
    pub fn new() -> Self {
        Self {  }
    }
}
