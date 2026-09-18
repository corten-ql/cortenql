// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/Introspection.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct Introspection {
    pub disallowed_introspection_fields: HashSet<String>,
    pub allowed_introspection_fields: HashSet<String>,
}

impl Introspection {
    pub fn new() -> Self {
        Self { disallowed_introspection_fields: set_of(SchemaMetaFieldDef::name, TypeMetaFieldDef::name), allowed_introspection_fields: set_of(TypeNameMetaFieldDef::name) }
    }

    pub fn check_introspection(&self, parameters: ExecutionParameters) -> Option<GraphQLError> {
        let ctx = parameters.execution_context.graph_ql_context;
        if !ctx.get_boolean(GJIntrospection::introspection_disabled, false) {
            return None;
        };
        let query_type = parameters.graph_ql_schema.query_type;
        let collected = collect_fields(query_type, parameters).collected_fields_map.values;
        return collected.todo!("translate CallExpression at Kotlin line 45");
    }
}
