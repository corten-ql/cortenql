// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/schema/base/ViaductInputType.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ToArgumentMapException {

}

impl ToArgumentMapException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 5
pub trait ViaductInputType {
    fn to_argument_map(&self) -> HashMap<String, Option<KotlinAny>> { todo!("map exception to Result at Kotlin line 6") }
    fn to_argument_map_with_nulls(&self) -> HashMap<String, Option<KotlinAny>> { todo!("map exception to Result at Kotlin line 8") }
}
