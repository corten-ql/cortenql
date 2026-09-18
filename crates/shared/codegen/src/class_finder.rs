// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/ctdiff/ClassFinder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait ClassFinder {
    fn find(&self, class_name: String) -> Class<KotlinAny>;
    fn get_class_annotations(&self, cls: Class<KotlinAny>) -> Vec<String>;
    fn get_field_annotations(&self, cls: Class<KotlinAny>, field_name: String) -> Vec<String>;
    fn get_method_signatures(&self, cls: Class<KotlinAny>) -> Vec<MethodInfo>;
    fn get_constructor_signatures(&self, cls: Class<KotlinAny>) -> Vec<ConstructorInfo>;
}

// Kotlin line 45
#[derive(Debug, Clone, PartialEq)]
pub struct MethodInfo {
    pub signature: String,
    pub modifiers: i32,
    pub annotations: Vec<String>,
}

impl MethodInfo {
    pub fn new(signature: String, modifiers: i32, annotations: Vec<String>) -> Self {
        Self { signature, modifiers, annotations }
    }
}

// Kotlin line 54
#[derive(Debug, Clone, PartialEq)]
pub struct ConstructorInfo {
    pub signature: String,
    pub modifiers: i32,
    pub annotations: Vec<String>,
}

impl ConstructorInfo {
    pub fn new(signature: String, modifiers: i32, annotations: Vec<String>) -> Self {
        Self { signature, modifiers, annotations }
    }
}
