use std::sync::Arc;

use apollo_compiler::ast::Field;
use apollo_compiler::Node;
use vd_engine_api::engine_selection_set::FieldDirectives;
use vd_engine_api::JsonMap;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::values_resolver::argument_values;

use super::engine_selection_set_impl::{Context, FieldSelection};

/// The directives on a field in a document.
pub(crate) struct FieldSelectionDirectives {
    field: Node<Field>,
    ctx: Arc<Context>,
}
impl FieldSelectionDirectives {
    pub(crate) fn of(selection: &FieldSelection, ctx: &Arc<Context>) -> Arc<dyn FieldDirectives> {
        Arc::new(Self { field: selection.field.clone(), ctx: ctx.clone() })
    }
}

impl FieldDirectives for FieldSelectionDirectives {
    fn has_directive(&self, name: &str, args: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable> {
        let mut directives = self.field.directives.iter().filter(|directive| directive.name == name);
        let Some(accepts) = args else { return Ok(directives.next().is_some()) };
        let schema = self.ctx.schema.schema();
        let Some(definition) = schema.directive_definitions.get(name) else { return Ok(false) };
        for directive in directives {
            let values =
                argument_values(schema, &definition.arguments, &directive.arguments, &self.ctx.variables)?;
            if accepts(&values) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
