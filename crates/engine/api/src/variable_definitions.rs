// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/VariableDefinitions.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;

// Kotlin line 6
pub trait VariableDefinitions {
    fn variable_names(&self) -> HashSet<String>;
}

// Kotlin line 10
#[derive(Debug, Clone, PartialEq)]
pub struct VariableFromArgumentDefinitions {
    pub variables: HashMap<String, String>,
    pub variable_names: HashSet<String>,
}

impl VariableFromArgumentDefinitions {
    pub fn new(variables: HashMap<String, String>) -> Self {
        Self { variables, variable_names: variables.keys }
    }
}

pub struct VariableFromArgumentDefinitions_Companion {
    pub empty: Inferred,
}

impl VariableFromArgumentDefinitions_Companion {
    pub fn new() -> Self {
        Self { empty: VariableFromArgumentDefinitions::new(HashMap::new()) }
    }
}

// Kotlin line 21
#[derive(Debug, Clone, PartialEq)]
pub struct VariableFromFieldDefinitions {
    pub variables: HashMap<String, String>,
    pub variable_names: HashSet<String>,
}

impl VariableFromFieldDefinitions {
    pub fn new(variables: HashMap<String, String>) -> Self {
        Self { variables, variable_names: variables.keys }
    }
}

pub struct VariableFromFieldDefinitions_Companion {
    pub empty: Inferred,
}

impl VariableFromFieldDefinitions_Companion {
    pub fn new() -> Self {
        Self { empty: VariableFromFieldDefinitions::new(HashMap::new()) }
    }
}

// Kotlin line 32
pub trait VariableFromFunctionDefinitions {
    async fn provide_variables(&self, object_data: Sync, arguments: HashMap<String, Option<KotlinAny>>, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>>;
}
