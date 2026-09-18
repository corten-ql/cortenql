// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/CheckerResult.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait CheckerResult {
    fn as_error(&self) -> Option<Error>;
}

pub trait CheckerResult_Error {
    fn error(&self) -> KotlinError;
    fn as_error(&self) -> Error { self }
    fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool;
    fn combine(&self, field_result: Error) -> Error;
}

pub struct CheckerResult_Success {
    pub as_error: Option<!>,
}

impl CheckerResult_Success {
    pub fn new() -> Self {
        Self { as_error: todo!("derive property at Kotlin line 56") }
    }
}

// Kotlin line 60
pub fn combine(receiver: CheckerResult, field_result: CheckerResult) -> Inferred { todo!("translate WhenExpression at Kotlin line 65") }
