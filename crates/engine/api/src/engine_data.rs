// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineData.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub type EngineSimpleData = KotlinAny;

// Kotlin line 6
pub type EngineInputData = KotlinAny;

// Kotlin line 9
pub type EngineInputListData = Vec<Option<EngineInputData>>;

// Kotlin line 12
pub type EngineInputObjectData = HashMap<String, Option<EngineInputData>>;

// Kotlin line 15
pub type EngineOutputData = KotlinAny;

// Kotlin line 18
pub type EngineOutputListData = Vec<Option<EngineOutputData>>;
