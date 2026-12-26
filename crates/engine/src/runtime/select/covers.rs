//! Tells whether one selection set selects everything that another one does.
//!
//! Selective resolvers use this to decide whether what a resolver already returned is enough for
//! the selections that are needed now.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;

use apollo_compiler::Name;
use cortenql_errors::throwable::Throwable;

use super::selection_set::{illegal, is_composite};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};

/// Selections on interfaces are compared for each type that implements them, at each level. So a small query can stand
/// for billions of comparisons, and each alias of a node is compared with the others. To resolve something again is
/// cheaper than those.
const MAX_COMPARISONS: usize = 100_000;

/// Whether `selections` has every field that `required` has. These leaf fields count as selected:
/// `implicit_fields` anywhere, and `implicit_top_level_fields` at the top.
///
/// Fields are compared for every object type that `required` can be on, by result key and field
/// name, and their arguments must have the same values. A field with selections is covered if
/// the selections below all matching fields together cover those below the required one.
/// Fails if a required field is not defined in the schema of `selections`.
///
/// `comparisons` counts how many selections were compared, for all calls that share it. After `MAX_COMPARISONS`, the
/// answer is no.
pub fn covers(
    selections: &dyn EngineSelectionSet,
    required: &dyn EngineSelectionSet,
    implicit_fields: &[&str],
    implicit_top_level_fields: &[&str],
    comparisons: &AtomicUsize,
) -> Result<bool, Throwable> {
    if std::ptr::addr_eq(selections, required) {
        return Ok(true);
    }
    let covers = Covers { schema: selections.schema(), implicit_fields, implicit_top_level_fields, comparisons };
    covers.covers(&[selections], required, true)
}

/// What stays the same for one call of `covers`.
struct Covers<'a> {
    schema: &'a EngineSchema,
    implicit_fields: &'a [&'a str],
    implicit_top_level_fields: &'a [&'a str],
    comparisons: &'a AtomicUsize,
}

impl Covers<'_> {
    /// Whether `selected` together have every field of `required`. A required type that the schema
    /// does not know requires nothing.
    fn covers(
        &self,
        selected: &[&dyn EngineSelectionSet],
        required: &dyn EngineSelectionSet,
        is_top_level: bool,
    ) -> Result<bool, Throwable> {
        let is_used_up = || self.comparisons.load(Relaxed) > MAX_COMPARISONS;
        // Before the selections are narrowed, which also takes time.
        if is_used_up() {
            return Ok(false);
        }
        let Ok(object_types) = self.schema.rels().possible_object_types(required.type_name()) else {
            return Ok(true);
        };
        for object_type in object_types.iter() {
            let required = required.selection_set_for_type(object_type)?;
            for selection in required.selections() {
                if !self.applies(&selection, object_type) {
                    continue;
                }
                if is_used_up() {
                    return Ok(false);
                }
                let matching = || self.matching(selected, object_type, &*required, &selection);
                let is_covered = if self.has_selections(object_type, &selection.field_name)? {
                    let matching = matching()?;
                    let nested: Vec<_> = matching
                        .iter()
                        .map(|selected| selected.selection_set_for_selection(object_type, &selection.selection_name))
                        .collect::<Result<_, _>>()?;
                    let nested: Vec<_> = nested.iter().map(|selected| &**selected).collect();
                    let required = required.selection_set_for_selection(object_type, &selection.selection_name)?;
                    !nested.is_empty() && self.covers(&nested, &*required, false)?
                } else {
                    let field = &selection.field_name.as_str();
                    let is_implicit = self.implicit_fields.contains(field)
                        || is_top_level && self.implicit_top_level_fields.contains(field);
                    is_implicit || !matching()?.is_empty()
                };
                if !is_covered {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The selection sets, narrowed to the object type, that have the selection with the same
    /// arguments.
    fn matching(
        &self,
        selected: &[&dyn EngineSelectionSet],
        object_type: &Name,
        required: &dyn EngineSelectionSet,
        selection: &EngineSelection,
    ) -> Result<Vec<Arc<dyn EngineSelectionSet>>, Throwable> {
        let name = &selection.selection_name;
        let arguments = required.arguments_of_selection(object_type, name)?.unwrap_or_default();
        let mut matching = Vec::new();
        for selected in selected {
            let possible = self.schema.rels().possible_object_types(selected.type_name());
            if !possible.is_ok_and(|possible| possible.contains(object_type)) {
                continue;
            }
            let selected = selected.selection_set_for_type(object_type)?;
            let candidates = selected.selections();
            self.comparisons.fetch_add(candidates.len(), Relaxed);
            let has_selection = candidates.iter().any(|candidate| {
                let is_same = candidate.field_name == selection.field_name && candidate.selection_name == *name;
                is_same && self.applies(candidate, object_type)
            });
            if has_selection && selected.arguments_of_selection(object_type, name)?.unwrap_or_default() == arguments {
                matching.push(selected);
            }
        }
        Ok(matching)
    }

    /// Whether the selection's type condition includes the object type.
    fn applies(&self, selection: &EngineSelection, object_type: &Name) -> bool {
        let possible = self.schema.rels().possible_object_types(&selection.type_condition);
        possible.is_ok_and(|possible| possible.contains(object_type))
    }

    /// Whether the type of the field is an object, interface or union. Fails for an unknown field.
    fn has_selections(&self, object_type: &Name, field: &str) -> Result<bool, Throwable> {
        let schema = self.schema.schema();
        let Ok(definition) = schema.type_field(object_type, field) else {
            return Err(illegal(format!("Selected field `{field}` is not defined on `{object_type}`")));
        };
        Ok(schema.types.get(definition.ty.inner_named_type()).is_some_and(is_composite))
    }
}
