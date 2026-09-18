// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GetIncrementalEntry.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::IncrementalEntry;

// Kotlin line 6
pub struct GetIncrementalEntry {

}

impl GetIncrementalEntry {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: ExecutionParameters, group: DeferDeliveryGroup, value: GroupValue) -> Object {
        let id = ctx.constants.ensure_id(group);
        let group_path = group.path.to_list();
        let value_path = value.path.to_list();
        todo!("translate CallExpression at Kotlin line 20");
        let sub_path = value_path.drop(group_path.len());
        return IncrementalEntry::Object::new(id, value.data, value.errors, todo!("translate SafeQualifiedExpression at Kotlin line 28"));
    }
}
