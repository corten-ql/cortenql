// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/missingresolver/disabled/ValidationCanBeDisabledFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::module_config_source::ModuleConfigSource;

// Kotlin line 7
pub struct ValidationCanBeDisabledFeatureAppTest {
    pub validate_resolver_completeness: bool,
}

impl ValidationCanBeDisabledFeatureAppTest {
    pub fn new() -> Self {
        Self { validate_resolver_completeness: false }
    }

    pub fn module_config_sources(&self) -> Vec<ModuleConfigSource> { vec![] }
}
