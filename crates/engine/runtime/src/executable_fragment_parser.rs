// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/fragment/ExecutableFragmentParser.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::fragment::Fragment;

// Kotlin line 6
pub trait ExecutableFragmentParser {
    fn parse(&self, fragment: Fragment) -> Document;
}
