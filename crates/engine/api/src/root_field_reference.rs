// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/RootFieldReference.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait RootFieldReference {
    fn root_field_path(&self) -> Vec<String>;
    fn type_(&self) -> GraphQLCompositeType;
    fn args(&self) -> HashMap<String, Option<KotlinAny>>;
}
