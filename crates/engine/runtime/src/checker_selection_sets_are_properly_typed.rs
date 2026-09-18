// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/CheckerSelectionSetsAreProperlyTyped.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::validator::Validator;

// Kotlin line 6
pub struct CheckerSelectionSetsAreProperlyTyped {
    schema: EngineSchema,
}

impl CheckerSelectionSetsAreProperlyTyped {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: CheckerExecutorValidationCtx) -> Inferred { ctx.todo!("translate CallExpression at Kotlin line 17") }
}

// Kotlin line 34
pub struct BadCheckerSelectionSetTypeException {
    pub msg: String,
}

impl BadCheckerSelectionSetTypeException {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
