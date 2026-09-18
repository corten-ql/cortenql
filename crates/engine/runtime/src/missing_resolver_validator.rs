// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/MissingResolverValidator.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::validator::Validator;

// Kotlin line 8
pub struct MissingResolverValidator {
    schema: EngineSchema,
}

impl MissingResolverValidator {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: MissingResolverValidationCtx) {
        let missing_field_resolvers = vec![];
        let missing_node_resolvers = vec![];
        self.schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 20");
        if missing_field_resolvers.is_not_empty() || missing_node_resolvers.is_not_empty() {
            todo!("map exception to Result at Kotlin line 40");
        };
    }
}

pub struct MissingResolverValidator_Companion {
    resolver_directive: String,
}

impl MissingResolverValidator_Companion {
    pub fn new() -> Self {
        Self { resolver_directive: "resolver".to_owned() }
    }
}

// Kotlin line 49
#[derive(Debug, Clone, PartialEq)]
pub struct MissingResolverValidationCtx {
    pub dispatcher_registry: DispatcherRegistry,
}

impl MissingResolverValidationCtx {
    pub fn new(dispatcher_registry: DispatcherRegistry) -> Self {
        Self { dispatcher_registry }
    }
}

// Kotlin line 53
pub struct MissingResolversException {
    pub missing_field_resolvers: Vec<String>,
    pub missing_node_resolvers: Vec<String>,
}

impl MissingResolversException {
    pub fn new(missing_field_resolvers: Vec<String>, missing_node_resolvers: Vec<String>) -> Self {
        Self { missing_field_resolvers, missing_node_resolvers }
    }
}
