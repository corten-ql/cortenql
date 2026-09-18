// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineObject.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait EngineObject {
    fn type_(&self) -> GraphQLObjectType;
}
