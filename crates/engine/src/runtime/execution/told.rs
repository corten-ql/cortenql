//! What a resolver is told about the selections on its field.
//!
//! Most resolvers get what the client selected. A selective resolver leaves out what it is not asked for, so it also has
//! to know what other resolvers and access checks need of its object, and of the objects below it. The plans of the
//! demands know that.
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::ast::{self, Field, Selection};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::query_size::MAX_LEVELS;
use cortenql_graphql::validation::{TOO_DEEP, TOO_LARGE};
use cortenql_graphql::value_extensions::collect_variable_references;

use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::runtime::execution::demand::{Demand, Origin, PlannedField};
use crate::runtime::execution::request::RequestState;
use crate::runtime::execution::variable_inliner::VariableInliner;
use crate::runtime::select::{create_selections, is_composite, typename_syntax};
use crate::runtime::value::Outcome;

/// How many fields a resolver is told about. The same field on two types is written twice, with everything below it, so
/// a query of a kilobyte could stand for billions.
pub const MAX_TOLD_FIELDS: usize = 50_000;

/// Whether the field has a selective resolver, or can lead to a node that has one.
pub fn is_selective(request: &RequestState, field: &PlannedField) -> Outcome<bool> {
    if field.resolver.as_ref().is_some_and(|resolver| resolver.dispatcher.resolver.is_selective()) {
        return Ok(true);
    }
    let nodes = &request.dispatcher_registry.node_resolvers;
    let type_name = field.definition.ty.inner_named_type();
    if nodes.is_empty() || !request.full_schema.schema().types.get(type_name).is_some_and(is_composite) {
        return Ok(false);
    }
    let types = request.full_schema.rels().possible_object_types(type_name)?;
    Ok(types.iter().filter_map(|name| nodes.get(name.as_str())).any(|dispatcher| dispatcher.resolver.is_selective()))
}

/// Whether variables are in the arguments of the field.
pub fn has_variable_arguments(field: &Node<Field>) -> bool {
    field.arguments.iter().any(|argument| !collect_variable_references(AstNode::Value(&argument.value)).is_empty())
}

/// The selections that a demand has on a type. `None` if the type has no fields.
///
/// With `needs_all`, also those of resolvers and access checks. Then there are no variables or fragments in them, because
/// they come from several places. Fails if there are more than [`MAX_TOLD_FIELDS`] or [`MAX_LEVELS`].
pub fn selections_for_resolver(
    request: &RequestState,
    demand: &Demand,
    type_name: &Name,
    needs_all: bool,
) -> Outcome<Option<Arc<dyn EngineSelectionSet>>> {
    if !request.active_schema.schema().types.get(type_name).is_some_and(is_composite) {
        return Ok(None);
    }
    let first = demand.parts.first().map(|part| part.origin.clone());
    let own = || demand.parts.iter().filter(|part| first.as_ref().is_some_and(|it| Arc::ptr_eq(it, &part.origin)));
    if needs_all {
        let mut writer = Writer { request, first: first.as_ref(), written: 0, has_others: false };
        let all = writer.selections_on(demand, type_name, MAX_LEVELS)?;
        if writer.has_others {
            let selections = ParsedSelections { selections: all, ..ParsedSelections::empty(type_name.as_str()) };
            return create_selections(&request.full_schema, selections, Default::default()).map(Some);
        }
    }
    let selections = ParsedSelections {
        selections: own().flat_map(|part| part.selections().iter().cloned()).collect(),
        fragments: first.as_ref().map(|origin| (*origin.fragments).clone()).unwrap_or_default(),
        ..ParsedSelections::empty(type_name.as_str())
    };
    let variables = first.as_ref().and_then(|origin| origin.variables.as_deref()).cloned().unwrap_or_default();
    create_selections(&request.full_schema, selections, variables).map(Some)
}

/// Writes everything that is needed of an object as syntax.
struct Writer<'a> {
    request: &'a RequestState,
    /// Where the selections on the field itself come from.
    first: Option<&'a Arc<Origin>>,
    /// How many fields were written.
    written: usize,
    /// Whether some fields come from another place.
    has_others: bool,
}

/// What is needed of an object if it has this type.
struct OnType {
    object_type: Name,
    selections: Vec<Selection>,
}

impl Writer<'_> {
    /// `levels` says how many more objects can be in each other.
    fn selections_on(&mut self, demand: &Demand, type_name: &Name, levels: usize) -> Outcome<Vec<Selection>> {
        if levels == 0 {
            return Err(Error::message(TOO_DEEP));
        }
        self.has_others |= !demand.later.is_empty();
        let schema = self.request.active_schema.schema();
        let types = self.request.active_schema.rels().possible_object_types(type_name)?;
        let mut by_type = Vec::new();
        for name in types.iter() {
            let Some(object_type) = schema.get_object(name) else { continue };
            let selections = self.selections_on_object(demand, object_type, levels)?;
            by_type.push(OnType { object_type: name.clone(), selections });
        }
        // Usually it is the same for all types of an interface.
        let is_same = by_type.windows(2).all(|pair| pair[0].selections == pair[1].selections);
        let has_all_fields = |selection: &Selection| match selection {
            Selection::Field(field) => schema.type_field(type_name, &field.name).is_ok(),
            _ => true,
        };
        let mut selections = match by_type.pop() {
            Some(only) if is_same && only.selections.iter().all(has_all_fields) => only.selections,
            Some(last) => {
                by_type.push(last);
                let used = by_type.into_iter().filter(|it| !it.selections.is_empty());
                used.map(|it| {
                    Selection::InlineFragment(Node::new(ast::InlineFragment {
                        type_condition: Some(it.object_type),
                        directives: Default::default(),
                        selection_set: it.selections,
                    }))
                })
                .collect()
            }
            None => Vec::new(),
        };
        if selections.is_empty() {
            selections.push(Selection::Field(typename_syntax()));
        }
        Ok(selections)
    }

    fn selections_on_object(
        &mut self,
        demand: &Demand,
        object_type: &GraphQLObjectType,
        levels: usize,
    ) -> Outcome<Vec<Selection>> {
        let plan = demand.plan(self.request, object_type)?;
        let mut selections = Vec::new();
        // The client keeps its aliases. Whoever builds the object by the names could else mix up two fields.
        let mut names: HashSet<Name> = HashSet::new();
        for field in &plan.fields {
            self.has_others |= !self.first.is_some_and(|first| Arc::ptr_eq(first, &field.selected.origin));
            if is_parent_field(&field.definition) || field.failure.is_some() {
                continue;
            }
            self.written += 1;
            if self.written > MAX_TOLD_FIELDS {
                return Err(Error::message(TOO_LARGE));
            }
            let is_own = self.first.is_some_and(|first| Arc::ptr_eq(first, &field.selected.origin));
            let own = field.selected.field.response_name();
            let wanted = if is_own { own } else { &field.key.name };
            let mut name = wanted.clone();
            let mut number = 1;
            while !names.insert(name.clone()) {
                number += 1;
                name = Name::new_unchecked(&format!("{wanted}_{number}"));
            }
            let alias = (name != field.key.name).then_some(name);
            let mut syntax = self.with_values(field)?;
            syntax.alias = alias;
            if !field.selected.field.selection_set.is_empty() {
                let below = field.definition.ty.inner_named_type();
                syntax.selection_set = self.selections_on(&field.below, below, levels - 1)?;
            }
            selections.push(Selection::Field(Node::new(syntax)));
        }
        Ok(selections)
    }

    /// The field with values in place of its variables, and without what is below it.
    fn with_values(&self, field: &PlannedField) -> Outcome<Field> {
        let mut own = Field::clone(&field.selected.field);
        own.selection_set.clear();
        own.directives.retain(|directive| directive.name != "skip" && directive.name != "include");
        let inliner = VariableInliner {
            schema: self.request.active_schema.clone(),
            variables: field.selected.origin.variables.clone().unwrap_or_default(),
            argument_definitions: field.definition.arguments.clone(),
        };
        Ok(Field::clone(&*inliner.field(&Node::new(own))?))
    }
}
