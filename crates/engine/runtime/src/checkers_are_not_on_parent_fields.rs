// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/CheckersAreNotOnParentFields.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::validator::Validator;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;

// Kotlin line 7
pub struct CheckersAreNotOnParentFields {
    schema: EngineSchema,
}

impl CheckersAreNotOnParentFields {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: CheckerExecutorValidationCtx) {
        let field_name = ctx.field_name.unwrap_or_else(|| return);
        if todo!("translate SafeQualifiedExpression at Kotlin line 13") == true {
            todo!("map exception to Result at Kotlin line 14");
        };
    }
}

// Kotlin line 21
pub struct CheckerOnParentFieldException {
    pub msg: String,
}

impl CheckerOnParentFieldException {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
