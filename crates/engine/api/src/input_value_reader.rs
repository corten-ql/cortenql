// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/InputValueReader.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct InputValueReader {
    path: Vec<String>,
}

impl InputValueReader {
    pub fn new(path: Vec<String>) -> Self {
        Self { path }
    }

    pub fn read(&self, map: HashMap<String, Option<KotlinAny>>) -> Option<KotlinAny> {
        let mut result: KotlinAny = map;
        todo!("translate ForExpression at Kotlin line 18");
        return result;
    }
}
