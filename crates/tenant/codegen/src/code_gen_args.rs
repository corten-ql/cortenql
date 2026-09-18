// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/CodeGenArgs.kt
use std::collections::{HashMap, HashSet};
use crate::base_type_mapper::BaseTypeMapper;
use vd_shared_utils::timer::Timer;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct CodeGenArgs {
    pub module_name: Option<String>,
    pub pkg_for_generated_classes: String,
    pub include_ineligible_types_for_testing_only: bool,
    pub exclude_cross_module_fields: bool,
    pub java_target_version: Option<i32>,
    pub worker_number: i32,
    pub worker_count: i32,
    pub timer: Timer,
    pub base_type_mapper: BaseTypeMapper,
    pub generated_type_names_allowlist: Option<HashSet<String>>,
}

impl CodeGenArgs {
    pub fn new(module_name: Option<String>, pkg_for_generated_classes: String, include_ineligible_types_for_testing_only: bool, exclude_cross_module_fields: bool, java_target_version: Option<i32>, worker_number: i32, worker_count: i32, timer: Timer, base_type_mapper: BaseTypeMapper, generated_type_names_allowlist: Option<HashSet<String>>) -> Self {
        Self { module_name, pkg_for_generated_classes, include_ineligible_types_for_testing_only, exclude_cross_module_fields, java_target_version, worker_number, worker_count, timer, base_type_mapper, generated_type_names_allowlist }
    }
}
