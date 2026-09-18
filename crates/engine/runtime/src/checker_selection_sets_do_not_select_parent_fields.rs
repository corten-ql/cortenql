// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/CheckerSelectionSetsDoNotSelectParentFields.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use crate::validator::Validator;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;

// Kotlin line 16
pub struct CheckerSelectionSetsDoNotSelectParentFields {
    schema: EngineSchema,
}

impl CheckerSelectionSetsDoNotSelectParentFields {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: CheckerExecutorValidationCtx) {
        let violations = ctx.executor.required_selection_sets.todo!("translate CallExpression at Kotlin line 21");
        if violations.is_not_empty() {
            todo!("map exception to Result at Kotlin line 28");
        };
    }

    fn with_variables_resolver_selection_sets(&self) -> Vec<RequiredSelectionSet> { vec![self] + variables_resolvers.todo!("translate CallExpression at Kotlin line 36").todo!("translate CallExpression at Kotlin line 36") }

    fn parent_field_coordinates(&self) -> HashSet<String> {
        let coordinates = HashSet::new();
        let visited_fragments = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 42");
        todo!("translate SafeQualifiedExpression at Kotlin line 65");
        return coordinates;
    }

    fn composite_type(&self, name: String) -> Option<GraphQLCompositeType> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 69") }
}

// Kotlin line 72
pub struct ParentFieldInCheckerSelectionSetException {
    pub msg: String,
}

impl ParentFieldInCheckerSelectionSetException {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
