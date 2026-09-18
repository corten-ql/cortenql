// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineDataReader.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct EngineDataReader {
    path: Vec<String>,
    path_string: Inferred,
}

impl EngineDataReader {
    pub fn new(path: Vec<String>) -> Self {
        Self { path, path_string: path.join_to_string(".".to_owned()) }
    }

    pub fn read(&self, data: Sync) -> Option<KotlinAny> { read(0, data) }

    fn read(&self, path_index: i32, data: Option<KotlinAny>) -> Option<KotlinAny> { if path_index == self.path.len() {
        data;
    } else { if data == None {
        None;
    } else {
        let segment = self.path[path_index];
        todo!("translate CallExpression at Kotlin line 35");
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 38");
        let next_data = data.get(segment);
        read(path_index + 1, next_data);
    } } }
}
