// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/utils/Names.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub const ID: &'static str = "\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*";

// Kotlin line 8
pub const JAVA_BINARY_NAME_REGEX: &'static str = "($ID[.])*$ID(\\$$$ID)*";

// Kotlin line 10
pub struct JavaIdName {
    name: String,
}

impl JavaIdName {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn to_string(&self) -> Inferred { self.name }
}

pub struct JavaIdName_Companion {
    checker: Inferred,
}

impl JavaIdName_Companion {
    pub fn new() -> Self {
        Self { checker: ID::to_regex() }
    }
}

// Kotlin line 28
pub struct JavaName {
    name: String,
    pub as_km_name: KmName,
}

impl JavaName {
    pub fn new(name: String) -> Self {
        Self { name, as_km_name: todo!("derive property at Kotlin line 42") }
    }

    pub fn to_string(&self) -> Inferred { self.name }
}

pub struct JavaName_Companion {
    checker: String,
}

impl JavaName_Companion {
    pub fn new() -> Self {
        Self { checker: format!("({}[.])*{}", id, id).to_regex() }
    }
}

// Kotlin line 52
pub struct JavaBinaryName {
    name: String,
    pub as_km_name: KmName,
}

impl JavaBinaryName {
    pub fn new(name: String) -> Self {
        Self { name, as_km_name: todo!("derive property at Kotlin line 68") }
    }

    pub fn to_string(&self) -> Inferred { self.name }
}

pub struct JavaBinaryName_Companion {
    checker: Inferred,
}

impl JavaBinaryName_Companion {
    pub fn new() -> Self {
        Self { checker: JAVA_BINARY_NAME_REGEX::to_regex() }
    }
}

// Kotlin line 77
pub struct KmName {
    name: String,
    pub as_java_name: JavaName,
    pub as_java_binary_name: JavaBinaryName,
}

impl KmName {
    pub fn new(name: String) -> Self {
        Self { name, as_java_name: todo!("derive property at Kotlin line 92"), as_java_binary_name: todo!("derive property at Kotlin line 94") }
    }

    pub fn as_type(&self) -> KmType { KmType::new()::todo!("translate CallExpression at Kotlin line 96") }

    pub fn as_nullable_type(&self) -> KmType { as_type().todo!("translate CallExpression at Kotlin line 98") }

    pub fn append(&self, tail: String) -> Inferred { KmName::new(self.name + tail) }

    pub fn to_string(&self) -> Inferred { self.name }
}

pub struct KmName_Companion {
    checker: String,
}

impl KmName_Companion {
    pub fn new() -> Self {
        Self { checker: format!("({}/)*{}(\\.{})*", id, id, id).to_regex() }
    }
}
