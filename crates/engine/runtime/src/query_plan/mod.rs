//! The engine's own form of a selection set. It knows about required selection sets and variables.
pub mod cached;
pub mod factory;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast;
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node, Schema};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use vd_engine_api::required_selection_set::RequiredSelectionSetId;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::parsed_selections::FragmentDefinitions;

use crate::constraints::Constraints;
use crate::index::Index;

/// Finds the plan that was built for a required selection set.
pub type QueryPlanIndex = Index<RequiredSelectionSetId, Arc<QueryPlan>>;

#[derive(Clone)]
pub struct QueryPlan {
    pub selection_set: Arc<SelectionSet>,
    pub fragments: Fragments,
    /// Produce the values of variables at execution time.
    pub variables_resolvers: Vec<Arc<dyn VariablesResolver>>,
    /// The required selection sets to resolve before any selection of this plan.
    pub child_plan_ids: Vec<RequiredSelectionSetId>,
    /// The plans below this one, but not this plan itself.
    base_index: QueryPlanIndex,
    pub attribution: Option<ExecutionAttribution>,
    /// Decides at execution time whether this plan runs.
    pub execution_condition: Arc<dyn QueryPlanExecutionCondition>,
    pub variable_definitions: Vec<ast::VariableDefinition>,
    /// The required selection set that this plan is for, if any.
    pub required_selection_set_id: Option<RequiredSelectionSetId>,
    contains_defer: OnceLock<bool>,
}

impl QueryPlan {
    pub fn parent_type(&self) -> &Name {
        &self.selection_set.parent_type
    }

    pub(crate) fn with_selection_set(&self, selection_set: Arc<SelectionSet>) -> Self {
        Self { selection_set, contains_defer: OnceLock::new(), ..self.clone() }
    }

    /// Finds this plan and the plans below it.
    pub fn index(self: &Arc<Self>) -> QueryPlanIndex {
        match self.required_selection_set_id {
            None => self.base_index.clone(),
            // Not stored in the plan, because it would keep itself alive.
            Some(id) => self.base_index.merge(&Index::single(id, self.clone())),
        }
    }

    /// Whether there is a `@defer` in this plan or a fragment it uses, even with `if: false`.
    pub fn contains_defer_directive(&self) -> bool {
        *self.contains_defer.get_or_init(|| {
            let mut fragments = self.fragments.map.values().map(|fragment| &fragment.selection_set);
            self.selection_set.contains_defer_directive() || fragments.any(|set| set.contains_defer_directive())
        })
    }
}

/// One index with the plans of all these indexes.
pub fn flatten_index<'a>(plans: impl IntoIterator<Item = &'a Arc<QueryPlan>>) -> QueryPlanIndex {
    plans.into_iter().fold(Index::default(), |all, plan| all.merge(&plan.index()))
}

/// Tells where a variable is used, so that this is known at execution time without another look at
/// the syntax. Field collection only needs the variables of conditional directives, for example.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SelectionVariableReference {
    pub name: Name,
    pub kind: VariableUse,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariableUse {
    FieldArgument,
    /// In `@skip` or `@include`.
    ConditionalDirective,
    Directive,
}

#[derive(Clone)]
pub enum Selection {
    Field(Arc<Field>),
    InlineFragment(InlineFragment),
    FragmentSpread(FragmentSpread),
}
impl Selection {
    pub fn constraints(&self) -> &Constraints {
        match self {
            Self::Field(field) => &field.constraints,
            Self::InlineFragment(fragment) => &fragment.constraints,
            Self::FragmentSpread(spread) => &spread.constraints,
        }
    }
    pub fn variable_references(&self) -> &[SelectionVariableReference] {
        match self {
            Self::Field(field) => &field.variable_references,
            Self::InlineFragment(fragment) => &fragment.variable_references,
            Self::FragmentSpread(spread) => &spread.variable_references,
        }
    }
    /// The `@defer` on a fragment.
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
    pub result_key: Name,
    pub constraints: Constraints,
    pub field: Node<ast::Field>,
    pub selection_set: Option<Arc<SelectionSet>>,
    pub child_plans: Vec<FieldChildPlan>,
    pub field_type_child_plans: Arc<dyn FieldTypeChildPlans>,
    /// The field whose resolver produced the object that this field is on, or this field if it has
    /// a resolver. Only for observability. Whether a field has a resolver depends on the concrete
    /// type, so that is looked up at execution time.
    pub resolved_by_coordinate: Option<Coordinate>,
    pub variable_references: Vec<SelectionVariableReference>,
}
impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.field.fmt(f)
    }
}

#[derive(Clone)]
pub struct InlineFragment {
    pub selection_set: Arc<SelectionSet>,
    pub constraints: Constraints,
    pub variable_references: Vec<SelectionVariableReference>,
    pub inline_fragment: Option<Node<ast::InlineFragment>>,
}

#[derive(Clone)]
pub struct FragmentSpread {
    pub name: Name,
    pub constraints: Constraints,
    pub variable_references: Vec<SelectionVariableReference>,
    pub fragment_spread: Option<Node<ast::FragmentSpread>>,
}

pub struct FragmentDefinition {
    pub selection_set: Arc<SelectionSet>,
    pub definition: Node<ast::FragmentDefinition>,
    pub child_plan_ids: Vec<RequiredSelectionSetId>,
    pub variable_references: Vec<SelectionVariableReference>,
    /// Finds the plans below this fragment. Those for the variables of a spread are not in here.
    pub index: QueryPlanIndex,
}

/// The fragments of a plan. Cheap to clone.
#[derive(Clone, Default)]
pub struct Fragments {
    pub map: Arc<IndexMap<Name, Arc<FragmentDefinition>>>,
    /// All fragments of the document. `map` does not have those that planning left out.
    pub source: Arc<FragmentDefinitions>,
}
impl Fragments {
    pub fn get(&self, name: &str) -> Option<&Arc<FragmentDefinition>> {
        self.map.get(name)
    }
}

#[derive(Clone)]
pub struct SelectionSet {
    /// The type that the fields directly in here are on.
    pub parent_type: Name,
    pub selections: Vec<Selection>,
    /// The variables of the selection that this set belongs to, as in `user @include(if: $show) { id }`.
    /// Field collection may start at a nested set, and then it does not see that selection.
    pub enclosing_variable_references: Vec<SelectionVariableReference>,
    /// Result keys that are missing because of `@skip` or `@include`, with the type they are on.
    pub conditionally_excluded_coordinates: IndexSet<Coordinate>,
}
impl SelectionSet {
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

    /// Does not look into spread fragments.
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

struct ToAst<'a> {
    schema: &'a Schema,
    /// By the address of the selection set. A set that is used twice gives the same nodes.
    converted: HashMap<*const SelectionSet, Vec<ast::Selection>>,
}
impl ToAst<'_> {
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
    fn plans_for(&self, object_type: &str) -> Result<Vec<Arc<QueryPlan>>, Throwable>;
}
/// For fields that have no objects as values.
pub struct NoChildPlans;
impl FieldTypeChildPlans for NoChildPlans {
    fn plans_for(&self, _object_type: &str) -> Result<Vec<Arc<QueryPlan>>, Throwable> {
        Ok(Vec::new())
    }
}
