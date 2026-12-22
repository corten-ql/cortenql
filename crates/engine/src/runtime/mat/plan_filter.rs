//! Makes smaller plans of existing ones.
//!
//! A materialization runs a resolver for some fields only. Its plan is the plan of the request, cut down to
//! the key tree of those fields.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use apollo_compiler::ast;
use apollo_compiler::collections::IndexSet;
use apollo_compiler::{name, Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::masked_set::MaskedSet;
use cortenql_graphql::value_extensions::collect_variable_references;

use super::key_tree_builder::PlanContext;
use super::{Fields, KeyTree};
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::runtime::constraints::Constraints;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::query_plan::{Field, InlineFragment, NoChildPlans, QueryPlan, Selection, SelectionSet};
use crate::runtime::value::Outcome;

/// The plan with only the fields that `shape` has.
///
/// Each object type of the shape is done on its own. A field that is wanted on one implementation of
/// an interface must not be added to the others.
///
/// `source` are the selections of the plan to start from. Selections on an abstract type can be
/// narrowed to an object type.
///
/// The result keeps only the variables that are still used, with their resolvers and the child plans of
/// those, and has no fragments to spread.
pub fn filter_plan(
    plan: &QueryPlan,
    shape: &KeyTree,
    context: &PlanContext,
    source: &Arc<SelectionSet>,
    object_type: Option<&Name>,
) -> Outcome<QueryPlan> {
    let context = context.for_plan(plan);
    let mut filter = PlanFilter { context: &context, projected: HashMap::new() };
    let selection_set = filter.project(source, shape, object_type)?;
    let used = used_variables(&selection_set);
    let resolvers = plan.variables_resolvers.iter();
    let variables_resolvers: Vec<_> = resolvers
        .filter(|resolver| resolver.variable_names().iter().any(|name| used.contains(name.as_str())))
        .cloned()
        .collect();
    let required = variables_resolvers.iter().filter_map(|resolver| resolver.required_selection_set());
    let child_plan_ids: IndexSet<RequiredSelectionSetId> = required.map(|required| required.id()).collect();
    let mut filtered = plan.with_selection_set(selection_set);
    // Nothing is spread any more. The text is still needed for the locations of errors.
    filtered.fragments.map = Arc::default();
    filtered.variables_resolvers = variables_resolvers;
    filtered.child_plan_ids = child_plan_ids.into_iter().collect();
    filtered.variable_definitions.retain(|definition| used.contains(&definition.name));
    Ok(filtered)
}

/// Cuts selections down to a shape, and remembers the results.
struct PlanFilter<'a> {
    context: &'a PlanContext,
    /// By the addresses of the selections and the shape. Shapes share their subtrees.
    projected: HashMap<(*const SelectionSet, usize, Option<Name>), Arc<SelectionSet>>,
}

impl PlanFilter<'_> {
    /// The selections of `source` that `shape` has.
    ///
    /// On an object type the result has the fields directly. On an abstract type it has an inline fragment for
    /// each object type of the shape. Fails if the shape has another type than the object type.
    fn project(
        &mut self,
        source: &Arc<SelectionSet>,
        shape: &KeyTree,
        object_type: Option<&Name>,
    ) -> Outcome<Arc<SelectionSet>> {
        let key = (Arc::as_ptr(source), shape.address(), object_type.cloned());
        if let Some(projected) = self.projected.get(&key) {
            return Ok(projected.clone());
        }
        let schema = self.context.collect.schema.schema();
        let own_type = Some(&source.parent_type).filter(|name| schema.get_object(name).is_some());
        let fields_by_type = shape.keys_by_type();
        let mut projected = SelectionSet { selections: Vec::new(), ..SelectionSet::clone(source) };
        match object_type.or(own_type) {
            Some(object_type) => {
                if fields_by_type.keys().any(|other| other != object_type) {
                    let message =
                        format!("Selection set on `{object_type}` cannot be projected to another concrete type");
                    return Err(IllegalStateException(message).into());
                }
                projected.parent_type = object_type.clone();
                if let Some(fields) = fields_by_type.get(object_type) {
                    projected.selections = self.project_for_type(source, object_type, fields)?;
                }
            }
            None => {
                for (object_type, fields) in fields_by_type {
                    let selections = self.project_for_type(source, object_type, fields)?;
                    let branch =
                        SelectionSet { parent_type: object_type.clone(), selections, ..SelectionSet::clone(source) };
                    projected.selections.push(inline_fragment(object_type, Arc::new(branch))?);
                }
            }
        }
        let projected = Arc::new(projected);
        self.projected.insert(key, projected.clone());
        Ok(projected)
    }

    /// The fields of `source` on one object type that are in `fields`, or `__typename` if there are none. Fails
    /// if the shape has selections below a field that is not composite.
    fn project_for_type(
        &mut self,
        source: &Arc<SelectionSet>,
        object_type: &Name,
        fields: &Fields,
    ) -> Outcome<Vec<Selection>> {
        let context = self.context;
        let mut selections = Vec::new();
        for field in context.fields(source, object_type)?.fields.values() {
            let Some((definition, key)) = context.resolve(object_type, field)? else { continue };
            let Some(shape) = fields.get(&key) else { continue };
            let output_type = context.collect.schema.schema().types.get(definition.ty.inner_named_type());
            let is_composite = output_type.is_some_and(crate::runtime::select::is_composite);
            if !shape.is_empty() && !is_composite {
                let name = field.field_name();
                let message = format!("Field `{object_type}.{name}` has child selections but is not composite");
                return Err(IllegalArgumentException(message).into());
            }
            self.project_occurrences(field, shape, is_composite, &mut selections)?;
        }
        // Without selections, a type would not be valid GraphQL.
        if selections.is_empty() {
            selections.push(typename_selection());
        }
        Ok(selections)
    }

    /// Adds every occurrence of a field, with the selections below it cut down to `shape`.
    ///
    /// An occurrence is left out if the shape wants fields below it and it has none of them. The conditions of
    /// the result are only the directives on the field itself; the child plans are those of the first occurrence.
    fn project_occurrences(
        &mut self,
        field: &CollectedField,
        shape: &KeyTree,
        is_composite: bool,
        selections: &mut Vec<Selection>,
    ) -> Outcome<()> {
        for occurrence in field.occurrences() {
            let source = &occurrence.field;
            let below = if is_composite {
                let Some(below) = &source.selection_set else { continue };
                let below = self.project(below, shape, None)?;
                if !shape.is_empty() && below.selections.is_empty() {
                    continue;
                }
                Some(below)
            } else {
                None
            };
            let first = field.field();
            let mut projected = Field {
                constraints: Constraints::Unconstrained.with_directives(&source.field.directives)?,
                selection_set: below,
                child_plans: first.child_plans.clone(),
                field_type_child_plans: first.field_type_child_plans.clone(),
                resolved_by_coordinate: first.resolved_by_coordinate.clone(),
                ..Field::clone(source)
            };
            if let Some(below) = &projected.selection_set {
                projected.field.make_mut().selection_set = below.to_ast(self.context.collect.schema.schema());
            }
            selections.push(Selection::Field(Arc::new(projected)));
        }
        Ok(())
    }
}

/// `... on ObjectType { … }` with these selections.
fn inline_fragment(object_type: &Name, selection_set: Arc<SelectionSet>) -> Outcome<Selection> {
    Ok(Selection::InlineFragment(InlineFragment {
        selection_set,
        constraints: Constraints::new(&[], Some(MaskedSet::new([object_type.clone()])))?,
        variable_references: Vec::new(),
        inline_fragment: Some(Node::new(ast::InlineFragment {
            type_condition: Some(object_type.clone()),
            directives: Default::default(),
            selection_set: Vec::new(),
        })),
    }))
}

/// A `__typename` field as a selection of a plan.
fn typename_selection() -> Selection {
    let field = typename_syntax();
    Selection::Field(Arc::new(Field::without_plans(field.name.clone(), field, None)))
}
/// The syntax of a `__typename` field, for selections that would be empty otherwise.
pub(crate) fn typename_syntax() -> Node<ast::Field> {
    Node::new(ast::Field {
        alias: None,
        name: name!("__typename"),
        arguments: Vec::new(),
        directives: Default::default(),
        selection_set: Vec::new(),
    })
}

impl Field {
    /// A field that is always executed and needs nothing else.
    pub(crate) fn without_plans(
        result_key: Name,
        field: Node<ast::Field>,
        selection_set: Option<Arc<SelectionSet>>,
    ) -> Self {
        Self {
            result_key,
            constraints: Constraints::Unconstrained,
            field,
            selection_set,
            child_plans: Vec::new(),
            field_type_child_plans: Arc::new(NoChildPlans),
            resolved_by_coordinate: None,
            variable_references: Vec::new(),
        }
    }
}

/// The variables in the arguments and directives of the selections.
fn used_variables(selection_set: &Arc<SelectionSet>) -> HashSet<Name> {
    let mut names = HashSet::new();
    let mut visited = HashSet::new();
    let mut to_visit = vec![selection_set];
    while let Some(selection_set) = to_visit.pop() {
        if !visited.insert(Arc::as_ptr(selection_set)) {
            continue;
        }
        for selection in &selection_set.selections {
            let (arguments, directives) = match selection {
                Selection::Field(field) => {
                    to_visit.extend(&field.selection_set);
                    (&field.field.arguments[..], Some(&field.field.directives))
                }
                Selection::InlineFragment(fragment) => {
                    to_visit.push(&fragment.selection_set);
                    (&[][..], fragment.inline_fragment.as_ref().map(|fragment| &fragment.directives))
                }
                Selection::FragmentSpread(spread) => {
                    (&[][..], spread.fragment_spread.as_ref().map(|spread| &spread.directives))
                }
            };
            let of_directives = directives.into_iter().flat_map(|directives| directives.iter());
            let arguments = arguments.iter().chain(of_directives.flat_map(|directive| &directive.arguments));
            for argument in arguments {
                names.extend(collect_variable_references(AstNode::Value(&argument.value)));
            }
        }
    }
    names
}
