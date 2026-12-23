//! Query plans: the engine's own form of an operation, ready to execute.
//!
//! A [`QueryPlan`] is built once from the syntax of a document, of a subquery or of a required
//! selection set, and is then executed any number of times. It holds what execution would
//! otherwise work out for every request:
//!
//! - a tree of [`SelectionSet`]s whose [`Selection`]s carry `Constraints`: the `@skip` and
//!   `@include` conditions and the object types a selection applies to. Selections that can
//!   never apply are left out when the plan is built;
//! - the fragments that the plan spreads, each planned once ([`Fragments`]);
//! - for every field, the plans of the required selection sets of its resolver and checkers
//!   ([`FieldChildPlan`]), and a lookup for the checkers of the type of its value
//!   ([`FieldTypeChildPlans`]);
//! - a [`QueryPlanIndex`] that finds all those child plans by the id of their required
//!   selection set;
//! - the variables that the selections use, and the resolvers that produce their values.
//!
//! Data flow: `factory` turns syntax into plans (`QueryPlanFactory`), `cached` keeps the plans
//! of documents for later requests, and `runtime::execution` walks a plan: field collection
//! solves the constraints with the variables and the concrete type, and field resolution starts
//! the child plans of a field before its resolver.
pub mod cached;
pub mod factory;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::api::variables_resolver::VariablesResolver;
use apollo_compiler::ast;
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node, Schema};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::FragmentDefinitions;

use crate::runtime::constraints::Constraints;
use crate::runtime::execution::collect_fields::KnownFields;
use crate::runtime::index::Index;

/// Finds the plan that was built for a required selection set.
pub type QueryPlanIndex = Index<RequiredSelectionSetId, Arc<QueryPlan>>;

/// What to execute for one operation, fragment, subquery or required selection set.
///
/// A plan is immutable and shared between requests. The plans it depends on are not stored in it
/// directly: fields and fragments name them by id, and [`QueryPlan::index`] finds them.
#[derive(Clone)]
pub struct QueryPlan {
    /// The selections at the root of the plan.
    pub selection_set: Arc<SelectionSet>,
    /// The planned fragments that the selections of this plan spread, directly or through others.
    pub fragments: Fragments,
    /// Produce the values of variables at execution time.
    pub variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
    /// The required selection sets to resolve before any selection of this plan.
    pub child_plan_ids: Vec<RequiredSelectionSetId>,
    /// The plans below this one, but not this plan itself.
    base_index: QueryPlanIndex,
    /// Who this plan runs for, for observability. `None` for a client's operation unless the caller
    /// passed one.
    pub attribution: Option<ExecutionAttribution>,
    /// Decides at execution time whether this plan runs.
    pub execution_condition: Arc<dyn QueryPlanExecutionCondition>,
    /// The definitions of the variables that the kept selections can use, with types inferred from
    /// where they are used. Variables that only occur in selections that were left out are not here.
    pub variable_definitions: Vec<ast::VariableDefinition>,
    /// The required selection set that this plan is for, if any.
    pub required_selection_set_id: Option<RequiredSelectionSetId>,
    /// The cached answer of [`QueryPlan::contains_defer_directive`].
    contains_defer: OnceLock<bool>,
    /// The cached answer of [`QueryPlan::has_fixed_fields`].
    has_fixed_fields: OnceLock<bool>,
    /// The collected fields of `selection_set`. The copies of a plan share them.
    pub(crate) root_fields: Arc<KnownFields>,
}

impl QueryPlan {
    /// The type that the root selections are on: a root operation type, the type condition of a
    /// fragment, or the type of a subquery or required selection set.
    pub fn parent_type(&self) -> &Name {
        &self.selection_set.parent_type
    }

    /// A copy of this plan with other root selections. Everything else stays, so the new selections
    /// must only use fragments and child plans that this plan already has.
    pub(crate) fn with_selection_set(&self, selection_set: Arc<SelectionSet>) -> Self {
        Self {
            selection_set,
            contains_defer: OnceLock::new(),
            has_fixed_fields: OnceLock::new(),
            root_fields: Arc::default(),
            ..self.clone()
        }
    }

    /// Finds this plan and the plans below it.
    ///
    /// The plan itself is only in the index if it is for a required selection set.
    pub fn index(self: &Arc<Self>) -> QueryPlanIndex {
        match self.required_selection_set_id {
            None => self.base_index.clone(),
            // Not stored in the plan, because it would keep itself alive.
            Some(id) => self.base_index.merge(&Index::single(id, self.clone())),
        }
    }

    /// Whether there is a `@defer` in this plan or a fragment it uses, even with `if: false`.
    ///
    /// Child plans are not looked at. The answer is computed once and kept.
    pub fn contains_defer_directive(&self) -> bool {
        *self.contains_defer.get_or_init(|| {
            let mut fragments = self.fragments.map.values().map(|fragment| &fragment.selection_set);
            self.selection_set.contains_defer_directive() || fragments.any(|set| set.contains_defer_directive())
        })
    }

    /// Whether each request that runs this plan executes the same fields on an object of a type: no `@skip` or
    /// `@include` has a variable, and there is no `@defer`. Variables in arguments do not matter.
    ///
    /// Child plans are not looked at. The answer is computed once and kept.
    pub(crate) fn has_fixed_fields(&self) -> bool {
        *self.has_fixed_fields.get_or_init(|| {
            let mut fragments = self.fragments.map.values();
            !self.contains_defer_directive()
                && self.selection_set.has_fixed_fields()
                && fragments.all(|fragment| {
                    are_fixed(&fragment.variable_references) && fragment.selection_set.has_fixed_fields()
                })
        })
    }
}

/// Whether none of these variables decides if something is selected.
fn are_fixed(references: &[SelectionVariableReference]) -> bool {
    references.iter().all(|reference| reference.kind != VariableUse::ConditionalDirective)
}

/// One index with the plans of all these indexes.
pub fn flatten_index<'a>(plans: impl IntoIterator<Item = &'a Arc<QueryPlan>>) -> QueryPlanIndex {
    plans.into_iter().fold(Index::default(), |all, plan| all.merge(&plan.index()))
}

/// Tells where a variable is used, so that this is known at execution time without another look at
/// the syntax. Field collection only needs the variables of conditional directives, for example.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SelectionVariableReference {
    /// The name of the variable, without the `$`.
    pub name: Name,
    /// The kind of place that uses the variable.
    pub kind: VariableUse,
}
/// Where a selection uses a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariableUse {
    /// In an argument of a field, at any depth of its value.
    FieldArgument,
    /// In `@skip` or `@include`.
    ConditionalDirective,
    /// In an argument of any other directive.
    Directive,
}

/// One planned selection of a [`SelectionSet`].
#[derive(Clone)]
pub enum Selection {
    /// A field, with what is selected below it and the plans it needs.
    Field(Arc<Field>),
    /// An inline fragment, `... on Type { }` or `... { }`.
    InlineFragment(InlineFragment),
    /// A spread of a named fragment. Its selections are in the [`Fragments`] of the plan.
    FragmentSpread(FragmentSpread),
}
impl Selection {
    /// The conditions under which this selection is executed.
    pub fn constraints(&self) -> &Constraints {
        match self {
            Self::Field(field) => &field.constraints,
            Self::InlineFragment(fragment) => &fragment.constraints,
            Self::FragmentSpread(spread) => &spread.constraints,
        }
    }
    /// The variables that this selection itself uses, in its arguments and directives. Those of the
    /// selections below it and of a spread fragment's definition are not included.
    pub fn variable_references(&self) -> &[SelectionVariableReference] {
        match self {
            Self::Field(field) => &field.variable_references,
            Self::InlineFragment(fragment) => &fragment.variable_references,
            Self::FragmentSpread(spread) => &spread.variable_references,
        }
    }
    /// The `@defer` on a fragment. `None` for a field and for a fragment that was not made from
    /// syntax.
    pub fn defer_directive(&self) -> Option<&Node<ast::Directive>> {
        match self {
            Self::Field(_) => None,
            Self::InlineFragment(fragment) => fragment.inline_fragment.as_ref()?.directives.get("defer"),
            Self::FragmentSpread(spread) => spread.fragment_spread.as_ref()?.directives.get("defer"),
        }
    }
}

/// A selected field that was not collected yet. The constraints decide whether it will be.
#[derive(Clone)]
pub struct Field {
    /// The key of the field in the result: its alias, or else its name.
    pub result_key: Name,
    /// The conditions of the field and of the fragments around it, narrowed to the object types that
    /// the parent type can have.
    pub constraints: Constraints,
    /// The field as it was written, with its arguments and directives. Use `selection_set` and not
    /// the syntax for what is below it.
    pub field: Node<ast::Field>,
    /// What is selected below the field. `None` if nothing is, as for a scalar.
    pub selection_set: Option<Arc<SelectionSet>>,
    /// The plans for what the resolver and the checkers of this field require, for each object type
    /// that the parent type can have.
    pub child_plans: Vec<FieldChildPlan>,
    /// Gives the plans for the type checkers of the object that the field resolves to.
    pub field_type_child_plans: Arc<dyn FieldTypeChildPlans>,
    /// The field whose resolver produced the object that this field is on, or this field if it has
    /// a resolver. Only for observability. Whether a field has a resolver depends on the concrete
    /// type, so that is looked up at execution time.
    pub resolved_by_coordinate: Option<Coordinate>,
    /// The variables in the arguments and directives of this field.
    pub variable_references: Vec<SelectionVariableReference>,
}
/// Prints the field as it was written.
impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.field.fmt(f)
    }
}

/// A planned inline fragment.
#[derive(Clone)]
pub struct InlineFragment {
    /// The selections of the fragment. Their parent type is its type condition, or the enclosing
    /// type if it has none.
    pub selection_set: Arc<SelectionSet>,
    /// The conditions of the fragment and of what is around it, narrowed to the object types of its
    /// type condition.
    pub constraints: Constraints,
    /// The variables in the directives of the fragment.
    pub variable_references: Vec<SelectionVariableReference>,
    /// The fragment as it was written, for its directives such as `@defer`. `None` if it was not
    /// made from syntax.
    pub inline_fragment: Option<Node<ast::InlineFragment>>,
}

/// A planned spread of a named fragment.
#[derive(Clone)]
pub struct FragmentSpread {
    /// The name of the fragment. Find its definition in the [`Fragments`] of the plan.
    pub name: Name,
    /// The conditions of the spread and of what is around it, narrowed to the object types of the
    /// fragment's type condition.
    pub constraints: Constraints,
    /// The variables in the directives of the spread.
    pub variable_references: Vec<SelectionVariableReference>,
    /// The spread as it was written, for its directives such as `@defer`. `None` if it was not made
    /// from syntax.
    pub fragment_spread: Option<Node<ast::FragmentSpread>>,
}

/// A planned fragment definition. It is planned once on its type condition, whatever spreads it.
pub struct FragmentDefinition {
    /// The selections of the fragment, on its type condition.
    pub selection_set: Arc<SelectionSet>,
    /// The definition as it was written.
    pub definition: Node<ast::FragmentDefinition>,
    /// The required selection sets of the variables that the fragment uses. A plan that spreads the
    /// fragment adds them to its own.
    pub child_plan_ids: Vec<RequiredSelectionSetId>,
    /// The variables in the directives of the definition itself.
    pub variable_references: Vec<SelectionVariableReference>,
    /// Finds the plans below this fragment. Those for the variables of a spread are not in here.
    pub index: QueryPlanIndex,
}

/// The fragments of a plan. Cheap to clone.
#[derive(Clone, Default)]
pub struct Fragments {
    /// The planned fragments by name, in the order in which planning first reached them.
    pub map: Arc<IndexMap<Name, Arc<FragmentDefinition>>>,
    /// All fragments of the document. `map` does not have those that planning left out.
    pub source: Arc<FragmentDefinitions>,
}
impl Fragments {
    /// The planned fragment of this name. `None` if planning left it out, for example because every
    /// spread of it was dropped.
    pub fn get(&self, name: &str) -> Option<&Arc<FragmentDefinition>> {
        self.map.get(name)
    }
}

/// The planned selections on one type.
///
/// Aligned so that the counter of an `Arc` around it is not on the same cache line. All requests share this, and each
/// change of the counter would make the other threads load the data again.
#[derive(Clone)]
#[repr(align(64))]
pub struct SelectionSet {
    /// The type that the fields directly in here are on.
    pub parent_type: Name,
    /// The selections in document order, without those that can never apply.
    pub selections: Vec<Selection>,
    /// The variables of the selection that this set belongs to, as in `user @include(if: $show) { id }`.
    /// Field collection may start at a nested set, and then it does not see that selection.
    pub enclosing_variable_references: Vec<SelectionVariableReference>,
    /// Result keys that are missing because of `@skip` or `@include`, with the type they are on.
    pub conditionally_excluded_coordinates: IndexSet<Coordinate>,
}
impl SelectionSet {
    /// A set of these selections with no enclosing variables and no excluded coordinates.
    pub fn new(parent_type: Name, selections: Vec<Selection>) -> Self {
        Self {
            parent_type,
            selections,
            enclosing_variable_references: Vec::new(),
            conditionally_excluded_coordinates: IndexSet::default(),
        }
    }

    /// Puts the selections together in order.
    ///
    /// The parent types must be the same, or an abstract type with one of its object types. This
    /// happens if selections reach the same field through an interface and an implementation of it.
    /// The result is then on the object type. Fails for an empty list.
    pub fn merge(sets: &[Arc<Self>], schema: &EngineSchema) -> Result<Arc<Self>, Throwable> {
        let Some((first, rest)) = sets.split_first() else {
            return Err(IllegalArgumentException("No selection sets to merge".into()).into());
        };
        if rest.is_empty() {
            return Ok(first.clone());
        }
        let mut merged = Self::new(first.parent_type.clone(), Vec::new());
        for set in sets {
            merged.parent_type = merge_parent_types(&merged.parent_type, &set.parent_type, schema)?.clone();
            merged.selections.extend_from_slice(&set.selections);
            merged.enclosing_variable_references.extend_from_slice(&set.enclosing_variable_references);
            merged.conditionally_excluded_coordinates.extend(set.conditionally_excluded_coordinates.iter().cloned());
        }
        Ok(Arc::new(merged))
    }

    /// Whether a fragment in this set, at any depth, has `@defer`. Does not look into spread
    /// fragments.
    fn contains_defer_directive(&self) -> bool {
        self.selections.iter().any(|selection| {
            let below = match selection {
                Selection::Field(field) => field.selection_set.as_ref(),
                Selection::InlineFragment(fragment) => Some(&fragment.selection_set),
                Selection::FragmentSpread(_) => None,
            };
            selection.defer_directive().is_some() || below.is_some_and(|set| set.contains_defer_directive())
        })
    }

    /// See [`QueryPlan::has_fixed_fields`]. Spread fragments are not looked at.
    fn has_fixed_fields(&self) -> bool {
        are_fixed(&self.enclosing_variable_references)
            && self.selections.iter().all(|selection| {
                let below = match selection {
                    Selection::Field(field) => field.selection_set.as_deref(),
                    Selection::InlineFragment(fragment) => Some(&*fragment.selection_set),
                    Selection::FragmentSpread(_) => None,
                };
                are_fixed(selection.variable_references()) && below.is_none_or(Self::has_fixed_fields)
            })
    }

    /// These selections as syntax. What is below a field comes from this plan and not from the syntax
    /// that the field was made from.
    pub fn to_ast(&self, schema: &Schema) -> Vec<ast::Selection> {
        self.to_ast_within(&self.parent_type, schema)
    }

    /// For use in a field or fragment of another type. If the types differ, the result is wrapped in
    /// `... on` with the type of this set. That may not be necessary, but it does no harm.
    pub fn to_ast_within(&self, enclosing_type: &str, schema: &Schema) -> Vec<ast::Selection> {
        ToAst { schema, converted: HashMap::new() }.selection_set(self, enclosing_type)
    }
}

/// The more specific of two parent types: either one if they are equal, or the object type if the
/// other is an abstract type that it belongs to. Fails for any other pair.
fn merge_parent_types<'a>(a: &'a Name, b: &'a Name, schema: &EngineSchema) -> Result<&'a Name, Throwable> {
    let is_possible = |abstract_type: &Name, object_type: &Name| {
        schema.schema().get_object(object_type).is_some()
            && schema.rels().possible_object_types(abstract_type).is_ok_and(|types| types.contains(object_type))
    };
    if a == b || is_possible(b, a) {
        Ok(a)
    } else if is_possible(a, b) {
        Ok(b)
    } else {
        Err(IllegalArgumentException(format!("Cannot merge selection sets on `{a}` and `{b}`")).into())
    }
}

/// Converts planned selections back to syntax.
struct ToAst<'a> {
    /// Gives the types of fields, to decide where a type condition is needed.
    schema: &'a Schema,
    /// By the address of the selection set. A set that is used twice gives the same nodes.
    converted: HashMap<*const SelectionSet, Vec<ast::Selection>>,
}
impl ToAst<'_> {
    /// The selections of `set`, wrapped in `... on` with its parent type if that differs from
    /// `enclosing_type`.
    fn selection_set(&mut self, set: &SelectionSet, enclosing_type: &str) -> Vec<ast::Selection> {
        let address = std::ptr::from_ref(set);
        let converted = match self.converted.get(&address) {
            Some(converted) => converted.clone(),
            None => {
                let selections = set.selections.iter();
                let converted: Vec<_> =
                    selections.map(|selection| self.selection(selection, &set.parent_type)).collect();
                self.converted.insert(address, converted.clone());
                converted
            }
        };
        if set.parent_type == enclosing_type {
            return converted;
        }
        vec![ast::Selection::InlineFragment(Node::new(ast::InlineFragment {
            type_condition: Some(set.parent_type.clone()),
            directives: Default::default(),
            selection_set: converted,
        }))]
    }

    /// One selection as syntax. A field or inline fragment keeps its written arguments and directives
    /// and gets the planned selections below it. A spread stays a spread.
    fn selection(&mut self, selection: &Selection, parent_type: &Name) -> ast::Selection {
        match selection {
            Selection::Field(field) => {
                let selection_set = field.selection_set.as_ref().map_or_else(Vec::new, |set| {
                    let definition = self.schema.type_field(parent_type, &field.field.name);
                    let field_type = definition.map_or(&set.parent_type, |field| field.ty.inner_named_type());
                    self.selection_set(set, field_type)
                });
                let mut syntax = field.field.clone();
                if !selection_set.is_empty() || !syntax.selection_set.is_empty() {
                    syntax.make_mut().selection_set = selection_set;
                }
                ast::Selection::Field(syntax)
            }
            Selection::InlineFragment(fragment) => {
                let mut syntax = fragment.inline_fragment.clone().unwrap_or_else(|| {
                    Node::new(ast::InlineFragment {
                        type_condition: None,
                        directives: Default::default(),
                        selection_set: Vec::new(),
                    })
                });
                let enclosing_type = syntax.type_condition.as_ref().unwrap_or(parent_type);
                let selection_set = self.selection_set(&fragment.selection_set, enclosing_type);
                syntax.make_mut().selection_set = selection_set;
                ast::Selection::InlineFragment(syntax)
            }
            Selection::FragmentSpread(spread) => {
                let new = || ast::FragmentSpread { fragment_name: spread.name.clone(), directives: Default::default() };
                ast::Selection::FragmentSpread(spread.fragment_spread.clone().unwrap_or_else(|| Node::new(new())))
            }
        }
    }
}

/// A plan that a field needs, because its resolver or checker requires selections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChildPlan {
    /// Find the plan with this in the [`QueryPlanIndex`].
    pub required_selection_set_id: RequiredSelectionSetId,
    /// The type that the plan is on.
    pub parent_type: Name,
    /// The field with the resolver or checker.
    pub origin_coordinate: Coordinate,
}

/// Gives the plans for the type checkers of a field's value.
///
/// This is a lookup and not a map, because an interface can have many implementations, while
/// execution only needs the one that a field resolved to.
pub trait FieldTypeChildPlans: Send + Sync {
    /// The plans of what the type checkers of `object_type` require. Empty if it has none.
    ///
    /// Fails if a plan cannot be built.
    fn plans_for(&self, object_type: &str) -> Result<Vec<Arc<QueryPlan>>, Throwable>;
}
/// For fields that have no objects as values.
pub struct NoChildPlans;
impl FieldTypeChildPlans for NoChildPlans {
    fn plans_for(&self, _object_type: &str) -> Result<Vec<Arc<QueryPlan>>, Throwable> {
        Ok(Vec::new())
    }
}
