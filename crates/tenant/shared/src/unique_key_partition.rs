// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/UniqueKeyPartition.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
pub fn partition_by_unique_key<T, K>(values: Vec<T>, key_selector: Box<dyn Fn(T) -> K>) -> Vec<Vec<T>> {
    let groups = vec![];
    let occurrences = HashMap::new();
    values.todo!("translate CallExpression at Kotlin line 17");
    return groups;
}
