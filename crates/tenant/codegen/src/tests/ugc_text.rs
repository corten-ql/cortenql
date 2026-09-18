// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/types/UGCText.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct UGCText {

}

impl UGCText {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct UGCText_Companion {
    pub v1: Inferred,
    pub v2: Inferred,
}

impl UGCText_Companion {
    pub fn new() -> Self {
        Self { v1: UGCText::new(), v2: UGCText::new() }
    }
}
