//! Validates the selections that resolvers and checkers require.
//!
//! Each rule gets a coordinate and looks at all required selection sets there: those of the resolver and of the
//! checker of a field, or those of the checker of a type.
use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::Selection;
use apollo_compiler::collections::IndexSet;
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::selections_parser::ENTRY_POINT_FRAGMENT_NAME;
use cortenql_graphql::validation::{validate_document, ValidationError, ValidationErrorType};

use super::executor_validator::{required_at, RequiredSelectionsValidationCtx};
use super::required_selection_set_graph::RequiredSelectionSetGraph;
use super::validator::Validator;
use super::TypeOrFieldCoordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSetId};
use crate::api::JsonMap;
use crate::runtime::resolvers::dispatcher::RequiredSelectionSetRegistry;
use crate::runtime::select::EngineSelectionSetFactoryImpl;

/// Required selections must not use `@defer`, as they must be available synchronously.
///
/// Also checks the fragments that they use.
#[derive(Debug, Clone, Copy, Default)]
pub struct RequiredSelectionsDoNotUseDefer;
impl Validator<RequiredSelectionsValidationCtx> for RequiredSelectionsDoNotUseDefer {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        for required in context.required_selection_sets() {
            let usages: Vec<_> = required.selections().find_defer_usages().iter().map(ToString::to_string).collect();
            if !usages.is_empty() {
                return Err(IllegalArgumentException(format!(
                    "@defer is not allowed in required selection sets. Required selections for {} must resolve \
                     synchronously. Found: {}",
                    context.coordinate,
                    usages.join(", ")
                ))
                .into());
            }
        }
        Ok(())
    }
}

/// Required selections must be valid against the schema, like the selections of an operation.
///
/// Fragments that are not used are errors too.
pub struct RequiredSelectionsAreSchematicallyValid {
    schema: EngineSchema,
}
impl RequiredSelectionsAreSchematicallyValid {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<RequiredSelectionsValidationCtx> for RequiredSelectionsAreSchematicallyValid {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        for required_selection_set in context.required_selection_sets() {
            let selections = required_selection_set.selections();
            // There is no operation, so the normal rule finds every fragment unused.
            let mut errors = validate_document(self.schema.schema(), &selections.to_document());
            errors.retain(|error| error.error_type != ValidationErrorType::UnusedFragment);
            errors.extend(unused_fragments(selections));
            if !errors.is_empty() {
                let coordinate = context.coordinate.clone();
                return Err(RequiredSelectionsAreInvalid { coordinate, required_selection_set, errors }.into());
            }
        }
        Ok(())
    }
}

/// The fragments that no fragment uses, except for the one that has the selections.
fn unused_fragments(selections: &ParsedSelections) -> Vec<ValidationError> {
    fn collect<'a>(selections: &'a [Selection], used: &mut HashSet<&'a str>) {
        for selection in selections {
            match selection {
                Selection::FragmentSpread(spread) => {
                    used.insert(&spread.fragment_name);
                }
                Selection::Field(field) => collect(&field.selection_set, used),
                Selection::InlineFragment(fragment) => collect(&fragment.selection_set, used),
            }
        }
    }
    let fragments = &selections.fragments;
    if fragments.len() == 1 {
        return Vec::new();
    }
    let mut used = HashSet::new();
    fragments.iter().for_each(|fragment| collect(&fragment.selection_set, &mut used));
    let is_unused = |name: &str| name != ENTRY_POINT_FRAGMENT_NAME.as_str() && !used.contains(name);
    let error = |message| ValidationError::new(ValidationErrorType::UnusedFragment, message);
    let unused = fragments.iter().filter(|fragment| is_unused(&fragment.name));
    unused
        .map(|fragment| ValidationError {
            locations: fragments.source_location(fragment.location()).into_iter().collect(),
            ..error(format!("Fragment '{}' is unused.", fragment.name))
        })
        .collect()
}

/// Required selections do not fit the schema.
#[derive(Clone)]
pub struct RequiredSelectionsAreInvalid {
    /// The field or type whose resolver or checker requires them.
    pub coordinate: TypeOrFieldCoordinate,
    /// The selections that are invalid.
    pub required_selection_set: Arc<RequiredSelectionSet>,
    /// What is wrong with them.
    pub errors: Vec<ValidationError>,
}
impl fmt::Display for RequiredSelectionsAreInvalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.coordinate.field_name.is_some() { "Coordinate" } else { "Type" };
        writeln!(f, "{kind} {} has required selections that are not schematically valid", self.coordinate)?;
        writeln!(f, "Required selections:\n{}", self.required_selection_set.selections())?;
        writeln!(f, "Errors:")?;
        self.errors.iter().try_for_each(|error| writeln!(f, "{}", error.message))
    }
}
impl fmt::Debug for RequiredSelectionsAreInvalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl std::error::Error for RequiredSelectionsAreInvalid {}
impl CortenQLException for RequiredSelectionsAreInvalid {}

/// Validates that nothing depends on itself. See [`RequiredSelectionSetGraph`] for what counts as a
/// dependency.
///
/// This is strict, and finds cycles that might not be there at runtime. For example, `Obj.x` may not
/// require `iface { x }` if `Obj` implements the interface, even if `iface` never is an `Obj`.
pub struct RequiredSelectionsAreAcyclic {
    schema: EngineSchema,
    /// Resolves the fragments and type conditions of required selections.
    selection_set_factory: EngineSelectionSetFactoryImpl,
}
impl RequiredSelectionsAreAcyclic {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { selection_set_factory: EngineSelectionSetFactoryImpl::new(schema.clone()), schema }
    }

    /// The fields that are selected, and the types that they lead to, here and for the variables.
    /// Interfaces and unions are replaced by their object types.
    fn collect_from_required(
        &self,
        required: &RequiredSelectionSet,
        coordinates: &mut IndexSet<TypeOrFieldCoordinate>,
    ) -> Result<(), Throwable> {
        let selections = self.selection_set_factory.from_parsed(required.selections().clone(), JsonMap::new())?;
        self.collect_from_selections(&*selections, coordinates)?;
        let mut nested = required.variables_resolvers().iter().filter_map(|resolver| resolver.required_selection_set());
        nested.try_for_each(|required| self.collect_from_required(required, coordinates))
    }

    /// Adds a field coordinate for each selected field and each object type that can have it, and a type
    /// coordinate for each object type that a field with subselections can return. Introspection fields are left out.
    fn collect_from_selections(
        &self,
        selections: &dyn EngineSelectionSet,
        coordinates: &mut IndexSet<TypeOrFieldCoordinate>,
    ) -> Result<(), Throwable> {
        let rels = self.schema.rels();
        for selection in selections.selections() {
            if !selection.field_name.starts_with("__") {
                for object in rels.possible_object_types(&selection.type_condition)?.iter() {
                    coordinates.insert(TypeOrFieldCoordinate::field(object.as_str(), &selection.field_name));
                }
            }
        }
        for selection in selections.traversable_selections() {
            let nested = selections.selection_set_for_field(&selection.type_condition, &selection.field_name)?;
            for object in rels.possible_object_types(nested.type_name())?.iter() {
                coordinates.insert(TypeOrFieldCoordinate::of_type(object.as_str()));
            }
            self.collect_from_selections(&*nested, coordinates)?;
        }
        Ok(())
    }
}
impl Validator<RequiredSelectionsValidationCtx> for RequiredSelectionsAreAcyclic {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        let mut builder = GraphBuilder {
            validator: self,
            registry: &*context.registry,
            graph: RequiredSelectionSetGraph::default(),
            visited: HashSet::new(),
        };
        builder.add_coordinate(&context.coordinate)?;
        Ok(builder.graph.assert_acyclic()?)
    }
}

/// Builds the graph of everything that is reachable from one coordinate.
struct GraphBuilder<'a> {
    /// Collects the coordinates that a selection set selects.
    validator: &'a RequiredSelectionsAreAcyclic,
    /// Finds what is required at a coordinate.
    registry: &'a dyn RequiredSelectionSetRegistry,
    /// The graph so far.
    graph: RequiredSelectionSetGraph,
    /// The selection sets that were added already, with their coordinates.
    visited: HashSet<(RequiredSelectionSetId, TypeOrFieldCoordinate)>,
}
impl GraphBuilder<'_> {
    /// Adds what is required at a coordinate, and everything that this leads to.
    fn add_coordinate(&mut self, coordinate: &TypeOrFieldCoordinate) -> Result<(), Throwable> {
        for required in required_at(self.registry, coordinate) {
            if !self.visited.insert((required.id(), coordinate.clone())) {
                continue;
            }
            let mut selected = IndexSet::default();
            self.validator.collect_from_required(&required, &mut selected)?;
            if required.for_checker() {
                self.graph.add_checker_node(coordinate.clone(), selected.clone());
            } else {
                self.graph.add_resolver_node(coordinate.clone(), selected.clone());
            }
            selected.iter().try_for_each(|selected| self.add_coordinate(selected))?;
        }
        Ok(())
    }
}
