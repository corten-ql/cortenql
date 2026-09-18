// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/select/FieldSelectionDirectives.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::field_directives::FieldDirectives;

// Kotlin line 7
pub struct FieldSelectionDirectives {
    field: Field,
    ctx: EngineSelectionSetContext,
}

impl FieldSelectionDirectives {
    pub fn new(field: Field, ctx: EngineSelectionSetContext) -> Self {
        Self { field, ctx }
    }

    pub fn has_directive(&self, name: String, args: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> bool {
        let directives = self.field.directives.todo!("translate CallExpression at Kotlin line 20");
        if directives.is_empty() { return false };
        if args == None { return true };
        let directive_definition = self.ctx.schema.schema.get_directive(name).unwrap_or_else(|| return false);
        return directives.todo!("translate CallExpression at Kotlin line 25");
    }
}
