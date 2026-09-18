// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/BuildExecutionPlan.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionPlan {
    pub collected_fields_map: CollectedFieldsMap,
    pub new_collected_fields_maps: HashMap<HashSet<DeferUsage>, CollectedFieldsMap>,
}

impl ExecutionPlan {
    pub fn new(collected_fields_map: CollectedFieldsMap, new_collected_fields_maps: HashMap<HashSet<DeferUsage>, CollectedFieldsMap>) -> Self {
        Self { collected_fields_map, new_collected_fields_maps }
    }
}

// Kotlin line 15
pub struct BuildExecutionPlan {

}

impl BuildExecutionPlan {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, original_collected_fields_map: CollectedFieldsMap, parent_defer_usages: HashSet<DeferUsage>) -> ExecutionPlan {
        let collected_fields_map = HashMap::new();
        let new_collected_fields_maps = HashMap::new();
        todo!("translate ForExpression at Kotlin line 55");
        return ExecutionPlan::new(collected_fields_map, new_collected_fields_maps);
    }
}
