// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Color.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Color {
    RED,
    GREEN,
    BLUE
}

pub struct Color_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Color_Reflection {
    pub fn new() -> Self {
        Self { name: "Color".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 13") }
    }
}
