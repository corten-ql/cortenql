// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/types/Text.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct Text {

}

impl Text {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 5
pub struct I18nText {

}

impl I18nText {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct I18nText_Companion {
    pub v1: Inferred,
    pub v2: Inferred,
}

impl I18nText_Companion {
    pub fn new() -> Self {
        Self { v1: I18nText::new(), v2: I18nText::new() }
    }
}
