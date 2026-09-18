// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineObjectData.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait EngineObjectData {
    async fn fetch(&self, selection: String) -> Option<KotlinAny>;
    async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny>;
    async fn fetch_selections(&self) -> Vec<String>;
}

pub trait EngineObjectData_Sync {
    fn get(&self, selection: String) -> Option<KotlinAny>;
    fn get_or_null(&self, selection: String) -> Option<KotlinAny>;
    fn is_present(&self, selection: String) -> bool;
    fn get_selections(&self) -> Vec<String>;
}
