// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ParentSuppliedValue.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct ParentSuppliedValue {
    pub value: Option<KotlinAny>,
    pub is_supplied: Box<dyn Fn(GraphQLObjectType, String) -> bool>,
}

impl ParentSuppliedValue {
    pub fn new(value: Option<KotlinAny>, is_supplied: Box<dyn Fn(GraphQLObjectType, String) -> bool>) -> Self {
        Self { value, is_supplied }
    }
}
