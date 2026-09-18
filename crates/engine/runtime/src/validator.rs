// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/validation/Validator.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Validator<T> {
    fn validate(&self, t: T);
}

pub struct Validator_Companion {
    pub unvalidated: Validator<Option<KotlinAny>>,
    pub invalid: Validator<Option<KotlinAny>>,
}

impl Validator_Companion {
    pub fn new() -> Self {
        Self { unvalidated: todo!("translate CallExpression at Kotlin line 12"), invalid: todo!("translate CallExpression at Kotlin line 15") }
    }

    pub fn flatten<T>(&self) -> Validator<T> { todo!("translate CallExpression at Kotlin line 25") }
}
