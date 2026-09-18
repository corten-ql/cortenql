// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/SelectionSetVariable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait SelectionSetVariable {
    fn name(&self) -> String;
}

// Kotlin line 8
pub trait FromFieldVariable {
    fn name(&self) -> String;
    fn value_from_path(&self) -> String;
}

// Kotlin line 14
#[derive(Debug, Clone, PartialEq)]
pub struct FromObjectFieldVariable {
    pub name: String,
    pub value_from_path: String,
}

impl FromObjectFieldVariable {
    pub fn new(name: String, value_from_path: String) -> Self {
        Self { name, value_from_path }
    }
}

// Kotlin line 25
#[derive(Debug, Clone, PartialEq)]
pub struct FromQueryFieldVariable {
    pub name: String,
    pub value_from_path: String,
}

impl FromQueryFieldVariable {
    pub fn new(name: String, value_from_path: String) -> Self {
        Self { name, value_from_path }
    }
}

// Kotlin line 36
#[derive(Debug, Clone, PartialEq)]
pub struct FromArgumentVariable {
    pub name: String,
    pub value_from_path: String,
}

impl FromArgumentVariable {
    pub fn new(name: String, value_from_path: String) -> Self {
        Self { name, value_from_path }
    }
}
