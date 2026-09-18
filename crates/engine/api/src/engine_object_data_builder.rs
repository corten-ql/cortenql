// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineObjectDataBuilder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait EngineObjectDataBuilder {
    fn type_(&self) -> GraphQLObjectType;
    fn put(&self, selection: String, value: Option<KotlinAny>) -> EngineObjectDataBuilder;
    fn build(&self) -> Sync;
}

pub struct EngineObjectDataBuilder_Companion {

}

impl EngineObjectDataBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from(&self, type_: GraphQLObjectType) -> EngineObjectDataBuilder {
        return ResolvedEngineObjectData::Builder::new(type_);
    }
}
