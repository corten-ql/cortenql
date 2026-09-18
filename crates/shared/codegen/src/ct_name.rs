// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/CtName.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct CtName {
    name: String,
}

impl CtName {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn to_string(&self) -> Inferred { self.name }
}

pub struct CtName_Companion {
    id: String,
    java_binary_name_regex: String,
    checker: Inferred,
}

impl CtName_Companion {
    pub fn new() -> Self {
        Self { id: "\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*".to_owned(), java_binary_name_regex: todo!("translate StringTemplateExpression at Kotlin line 22"), checker: Regex::new(format!("{}(\\[\\])*", self.java_binary_name_regex)) }
    }
}
