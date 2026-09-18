// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/loaders/core/edges/EdgesQueryResponse.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct EdgesQueryResponse<T> {

}

impl<T> EdgesQueryResponse<T> {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct EdgesQueryResponse_Companion {
    pub v1: Inferred,
    pub v2: Inferred,
}

impl EdgesQueryResponse_Companion {
    pub fn new() -> Self {
        Self { v1: EdgesQueryResponse::new(), v2: EdgesQueryResponse::new() }
    }
}
