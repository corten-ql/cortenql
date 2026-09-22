//! Validates the access checkers.
use std::collections::{BTreeSet, HashSet};

use apollo_compiler::ast::{FieldDefinition, Selection};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Name;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;
use vd_shared_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};

use super::executor_validator::CheckerExecutorValidationCtx;
use super::validator::Validator;
use super::{message_exceptions, query_type_name};

message_exceptions! {
    BadCheckerSelectionSetTypeException,
    ParentFieldInCheckerSelectionSetException,
    CheckerOnParentFieldException,
}

/// Required selections must be on the type of the checker, or the type of its field, or on the
/// query type.
pub struct CheckerSelectionSetsAreProperlyTyped {
    schema: EngineSchema,
}
impl CheckerSelectionSetsAreProperlyTyped {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<CheckerExecutorValidationCtx> for CheckerSelectionSetsAreProperlyTyped {
    fn validate(&self, context: &CheckerExecutorValidationCtx) -> Result<(), Throwable> {
        let type_name = &context.coordinate.type_name;
        let query = query_type_name(&self.schema);
        let required = context.executor.required_selection_sets().values().flatten();
        let types = required.map(|required| required.selections().type_name.as_str());
        let mismatches: IndexSet<_> = types.filter(|actual| actual != type_name && *actual != query).collect();
        if mismatches.is_empty() {
            return Ok(());
        }
        Err(BadCheckerSelectionSetTypeException(format!(
            "{} has selection types ([{}]) that do not match object type ({type_name}) or root query type.",
            context.checker_description(),
            mismatches.into_iter().collect::<Vec<_>>().join(", ")
        ))
        .into())
    }
}

/// Looks at the selections that variables require, too.
pub struct CheckerSelectionSetsDoNotSelectParentFields {
    schema: EngineSchema,
}
impl CheckerSelectionSetsDoNotSelectParentFields {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    fn collect_from_required(&self, required: &RequiredSelectionSet, found: &mut BTreeSet<String>) {
        let ParsedSelections { type_name, selections, fragments } = required.selections();
        let mut finder = ParentFieldFinder { schema: &self.schema, fragments, visited: HashSet::new(), found };
        finder.selections_on(type_name, selections);
        for nested in required.variables_resolvers().iter().filter_map(|resolver| resolver.required_selection_set()) {
            self.collect_from_required(nested, found);
        }
    }
}
impl Validator<CheckerExecutorValidationCtx> for CheckerSelectionSetsDoNotSelectParentFields {
    fn validate(&self, context: &CheckerExecutorValidationCtx) -> Result<(), Throwable> {
        let mut violations = Vec::new();
        for (key, required) in context.executor.required_selection_sets() {
            let mut found = BTreeSet::new();
            if let Some(required) = required {
                self.collect_from_required(required, &mut found);
            }
            if !found.is_empty() {
                violations.push(format!("{key}: [{}]", found.into_iter().collect::<Vec<_>>().join(", ")));
            }
        }
        if violations.is_empty() {
            return Ok(());
        }
        Err(ParentFieldInCheckerSelectionSetException(format!(
            "{} selects @parent fields ({}). Access checkers may not read @parent fields.",
            context.checker_description(),
            violations.join("; ")
        ))
        .into())
    }
}

/// Skips what does not exist in the schema, which another validator reports.
struct ParentFieldFinder<'a, 'f> {
    schema: &'a EngineSchema,
    fragments: &'a FragmentDefinitions,
    visited: HashSet<&'a Name>,
    found: &'f mut BTreeSet<String>,
}
impl<'a> ParentFieldFinder<'a, '_> {
    fn selections_on(&mut self, type_name: &str, selections: &'a [Selection]) {
        let Some((type_name, ty)) = self.schema.schema().types.get_key_value(type_name) else { return };
        if !(ty.is_object() || ty.is_interface() || ty.is_union()) {
            return;
        }
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    let Some(definition) = field_definition(ty, &field.name) else { continue };
                    if is_parent_field(definition) {
                        self.found.insert(format!("{type_name}.{}", field.name));
                    }
                    self.selections_on(definition.ty.inner_named_type(), &field.selection_set);
                }
                Selection::InlineFragment(fragment) => {
                    let condition = fragment.type_condition.as_ref().unwrap_or(type_name);
                    self.selections_on(condition, &fragment.selection_set);
                }
                Selection::FragmentSpread(spread) => {
                    let Some(fragment) = self.fragments.get(&spread.fragment_name) else { continue };
                    if self.visited.insert(&spread.fragment_name) {
                        self.selections_on(&fragment.type_condition, &fragment.selection_set);
                    }
                }
            }
        }
    }
}

fn field_definition<'a>(ty: &'a ExtendedType, field: &str) -> Option<&'a FieldDefinition> {
    let fields = match ty {
        ExtendedType::Object(object) => &object.fields,
        ExtendedType::Interface(interface) => &interface.fields,
        _ => return None,
    };
    fields.get(field).map(|field| &***field)
}

pub struct CheckersAreNotOnParentFields {
    schema: EngineSchema,
}
impl CheckersAreNotOnParentFields {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<CheckerExecutorValidationCtx> for CheckersAreNotOnParentFields {
    fn validate(&self, context: &CheckerExecutorValidationCtx) -> Result<(), Throwable> {
        let Some(field) = &context.coordinate.field_name else { return Ok(()) };
        let object = self.schema.schema().get_object(&context.coordinate.type_name);
        if object.and_then(|object| object.fields.get(field.as_str())).is_some_and(|field| is_parent_field(field)) {
            return Err(CheckerOnParentFieldException(format!(
                "{} is registered on a @parent field. Access checkers may not be registered on @parent fields.",
                context.checker_description()
            ))
            .into());
        }
        Ok(())
    }
}
