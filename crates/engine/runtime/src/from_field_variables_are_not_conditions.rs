// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/FromFieldVariablesAreNotConditions.kt
use std::collections::{HashMap, HashSet};
use crate::validator::Validator;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 11
pub struct FromFieldVariablesAreNotConditions {

}

impl FromFieldVariablesAreNotConditions {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        let all_sets = if ctx.field_name != None {
            ctx.required_selection_set_registry.get_required_selection_sets_for_field(ctx.type_name, ctx.field_name);
        } else {
            ctx.required_selection_set_registry.get_required_selection_sets_for_type(ctx.type_name);
        };
        all_sets.todo!("translate CallExpression at Kotlin line 23");
    }

    fn condition_variable_names(&self) -> HashSet<String> {
        let names = HashSet::new();
        let visited_fragments = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 47");
        visit(selections);
        return names;
    }
}
