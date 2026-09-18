// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GetNewDeferMap.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct GetNewDeferMap {

}

impl GetNewDeferMap {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, new_defer_usages: Vec<DeferUsage>, path: ResultPath, defer_map: DeferMap) -> DeferMap {
        if new_defer_usages.is_empty() {
            return defer_map;
        };
        let new_defer_map = defer_map.to_mutable_map();
        todo!("translate ForExpression at Kotlin line 23");
        return new_defer_map;
    }
}
