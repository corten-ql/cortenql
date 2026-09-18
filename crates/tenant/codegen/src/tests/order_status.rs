// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/OrderStatus.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderStatus {
    PENDING,
    CONFIRMED,
    COMPLETED,
    CANCELLED
}

pub struct OrderStatus_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl OrderStatus_Reflection {
    pub fn new() -> Self {
        Self { name: "OrderStatus".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 14") }
    }
}
