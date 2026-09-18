// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ResolverSelectionSetsAreProperlyTyped.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::validator::Validator;

// Kotlin line 6
pub struct ResolverSelectionSetsAreProperlyTyped {
    schema: EngineSchema,
}

impl ResolverSelectionSetsAreProperlyTyped {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: FieldResolverExecutorValidationCtx) -> Inferred { ctx.todo!("translate CallExpression at Kotlin line 16") }
}

// Kotlin line 41
pub struct BadResolverSelectionSetTypeException {
    pub msg: String,
}

impl BadResolverSelectionSetTypeException {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
