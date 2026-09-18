// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/EnsureID.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct EnsureID {
    ids: Inferred,
    next_id: Inferred,
}

impl EnsureID {
    pub fn new() -> Self {
        Self { ids: ConcurrentHashMap::new(), next_id: AtomicInteger::new() }
    }

    pub fn invoke(&self, group: DeferDeliveryGroup) -> String { self.ids.todo!("translate CallExpression at Kotlin line 16") }
}
