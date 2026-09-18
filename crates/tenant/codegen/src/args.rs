// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/Args.kt
use std::collections::{HashMap, HashSet};
use crate::base_type_mapper::BaseTypeMapper;

// Kotlin line 6
pub struct Args {
    pub tenant_package: String,
    pub tenant_package_prefix: String,
    pub tenant_name: String,
    pub grt_package: String,
    pub modern_module_generated_dir: Option<File>,
    pub metainf_generated_dir: Option<File>,
    pub resolver_generated_dir: File,
    pub is_feature_app_test: bool,
    pub base_type_mapper: BaseTypeMapper,
    pub tenant_schema_module_prefix: Option<String>,
}

impl Args {
    pub fn new(tenant_package: String, tenant_package_prefix: String, tenant_name: String, grt_package: String, modern_module_generated_dir: Option<File>, metainf_generated_dir: Option<File>, resolver_generated_dir: File, is_feature_app_test: bool, base_type_mapper: BaseTypeMapper, tenant_schema_module_prefix: Option<String>) -> Self {
        Self { tenant_package, tenant_package_prefix, tenant_name, grt_package, modern_module_generated_dir, metainf_generated_dir, resolver_generated_dir, is_feature_app_test, base_type_mapper, tenant_schema_module_prefix }
    }
}
