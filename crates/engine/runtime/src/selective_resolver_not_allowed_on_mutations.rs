// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/SelectiveResolverNotAllowedOnMutations.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::validator::Validator;

// Kotlin line 6
pub struct SelectiveResolverNotAllowedOnMutations {
    schema: EngineSchema,
}

impl SelectiveResolverNotAllowedOnMutations {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: FieldResolverExecutorValidationCtx) -> Inferred { ctx.todo!("translate CallExpression at Kotlin line 22") }
}

// Kotlin line 33
pub struct SelectiveResolverOnMutationException {
    pub msg: String,
}

impl SelectiveResolverOnMutationException {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
