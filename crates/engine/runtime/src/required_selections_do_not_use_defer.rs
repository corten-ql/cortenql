// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsDoNotUseDefer.kt
use std::collections::{HashMap, HashSet};
use crate::validator::Validator;

// Kotlin line 6
pub struct RequiredSelectionsDoNotUseDefer {

}

impl RequiredSelectionsDoNotUseDefer {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        let required_selections = if ctx.field_name != None {
            ctx.required_selection_set_registry.get_required_selection_sets_for_field(ctx.type_name, ctx.field_name);
        } else {
            ctx.required_selection_set_registry.get_required_selection_sets_for_type(ctx.type_name);
        };
        let owner = if ctx.field_name != None { todo!("translate StringTemplateExpression at Kotlin line 18") } else { ctx.type_name };
        required_selections.todo!("translate CallExpression at Kotlin line 20");
    }
}
