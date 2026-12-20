//! Lets a resolver ask for the directives of a selected field.
//!
//! Used by all selection sets of this module for `field_directives_of_selection`.
use std::sync::Arc;

use apollo_compiler::ast::Field;
use apollo_compiler::Node;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::values_resolver::argument_values;

use super::selection_set::Context;
use crate::api::engine_selection_set::FieldDirectives;
use crate::api::JsonMap;

/// The directives on a field in a document.
///
/// `has_directive` with an argument check coerces the arguments of each directive of that name
/// with the variables and the directive's definition, and asks the check until one accepts. It
/// gives `false` for a directive that the schema does not define, and fails if arguments cannot
/// be coerced.
pub(crate) struct FieldSelectionDirectives {
    /// The field as it was written.
    field: Node<Field>,
    /// The schema and the variables of the selection set that the field is in.
    ctx: Arc<Context>,
}
impl FieldSelectionDirectives {
    /// The directives of `field`, which is in a selection set with this context.
    pub(crate) fn of(field: &Node<Field>, ctx: &Arc<Context>) -> Arc<dyn FieldDirectives> {
        Arc::new(Self { field: field.clone(), ctx: ctx.clone() })
    }
}

impl FieldDirectives for FieldSelectionDirectives {
    fn has_directive(&self, name: &str, args: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable> {
        let mut directives = self.field.directives.iter().filter(|directive| directive.name == name);
        let Some(accepts) = args else { return Ok(directives.next().is_some()) };
        let schema = self.ctx.schema.schema();
        let Some(definition) = schema.directive_definitions.get(name) else { return Ok(false) };
        for directive in directives {
            let values = argument_values(schema, &definition.arguments, &directive.arguments, &self.ctx.variables)?;
            if accepts(&values) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
