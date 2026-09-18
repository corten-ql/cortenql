// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/CompositeOutput.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub trait CompositeOutput {

}

pub struct CompositeOutput_NotComposite {

}

impl CompositeOutput_NotComposite {
    pub fn new() -> Self {
        Self {  }
    }
}
