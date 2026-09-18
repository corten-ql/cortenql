// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/KotlinCodeGenArgs.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::base_type_mapper::BaseTypeMapper;
use vd_shared_utils::timer::Timer;

// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct KotlinCodeGenArgs {
    pub pkg_for_generated_classes: String,
    pub dir_for_output: File,
    pub timer: Timer,
    pub base_type_mapper: BaseTypeMapper,
}

impl KotlinCodeGenArgs {
    pub fn new(pkg_for_generated_classes: String, dir_for_output: File, timer: Timer, base_type_mapper: BaseTypeMapper) -> Self {
        Self { pkg_for_generated_classes, dir_for_output, timer, base_type_mapper }
    }
}
