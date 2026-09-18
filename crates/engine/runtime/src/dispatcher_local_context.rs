// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/context/DispatcherLocalContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
#[derive(Debug, Clone, PartialEq)]
pub struct DispatcherLocalContext {
    pub dispatcher: CoroutineDispatcher,
}

impl DispatcherLocalContext {
    pub fn new(dispatcher: CoroutineDispatcher) -> Self {
        Self { dispatcher }
    }
}
