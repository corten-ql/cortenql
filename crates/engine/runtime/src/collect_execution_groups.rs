// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/CollectExecutionGroups.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct CollectExecutionGroups {

}

impl CollectExecutionGroups {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: ExecutionParameters, new_collected_fields_maps: HashMap<HashSet<DeferUsage>, CollectedFieldsMap>) -> Vec<ExecutionGroupTask> { new_collected_fields_maps.todo!("translate CallExpression at Kotlin line 28") }
}
