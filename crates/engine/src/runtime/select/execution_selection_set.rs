//! The selection set that is a view of a query plan.
//!
//! During execution the selections below a field are already planned. `ExecutionSelectionSet`
//! shows them to resolvers as an `EngineSelectionSet` without going back to text. It collects the
//! fields of one level of the plan through fragments, as `EngineSelectionSetImpl` does for syntax,
//! and keeps the plan so that `project_owned` can cut it down to what a resolver owns.
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::{self, Argument};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::masked_set::MaskedSet;
use cortenql_graphql::type_relations::GraphQLTypeRelation;
use cortenql_graphql::values_resolver::argument_values;

use super::extensions::to_document;
use super::extensions::typename_syntax;
use super::field_selection_directives::FieldSelectionDirectives;
use super::owned_selections::project_owned_plan;
use super::selection_set::{illegal, no_selection, Context};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, FieldDirectives};
use crate::api::fragment::Fragment;
use crate::api::resolver_metadata::ResolverType;
use crate::api::JsonMap;
use crate::runtime::constraints::Constraints;
use crate::runtime::mat::PlanContext;
use crate::runtime::query_plan::{Field, InlineFragment, QueryPlan, Selection, SelectionSet};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// The selections of a query plan, as a selection set for resolvers. Cheap to clone.
///
/// Unlike one that is made from the text, this knows at every level which selections were dropped
/// because of `@skip` and `@include` when the plan was made.
#[derive(Clone)]
pub struct ExecutionSelectionSet {
    ctx: Arc<Ctx>,
    /// The type that the selections are narrowed to.
    type_name: Name,
    /// The selections of the plan that this is a view of. Their parent type can be wider than
    /// `type_name`.
    source: Arc<SelectionSet>,
    /// Whether the parent type of `source` counts as requested for `requests_type`. `false` if
    /// nothing selects it, as for the selections below a field that is not selected.
    requests_base_type: bool,
    /// The fields of `source` for all types. Shared by the views of the same selections that are
    /// narrowed to different types.
    collected: Arc<Collected>,
    /// The collected fields that apply to the type.
    fields: Arc<Vec<PlanField>>,
}

/// What all levels of one `ExecutionSelectionSet` share.
struct Ctx {
    /// The fragments of the plan and what its selections are collected with.
    plan_context: PlanContext,
    /// The variables and the schema. Fragments are found in the plan.
    names: Arc<Context>,
    /// Needed to find the selections that a resolver owns.
    plan: Option<Arc<QueryPlan>>,
}

/// A field of the plan with the type condition it was selected under.
#[derive(Clone)]
struct PlanField {
    /// The parent type of the selection set or fragment that the field is directly in.
    type_condition: Name,
    field: Arc<Field>,
    /// The constraints of the field and of the fragment spreads around it.
    constraints: Constraints,
}
impl PlanField {
    /// The name of the field in the schema.
    fn name(&self) -> &Name {
        &self.field.field.name
    }
    /// The names that identify this selection to resolvers.
    fn to_engine_selection(&self) -> EngineSelection {
        EngineSelection {
            type_condition: self.type_condition.to_string(),
            field_name: self.name().to_string(),
            selection_name: self.field.result_key.to_string(),
        }
    }
}

/// The selections without fragments.
#[derive(Default)]
struct Collected {
    /// All fields that the variables do not rule out, in order, for any type.
    fields: Vec<PlanField>,
    /// The parent types of the selection sets and fragments that were gone through.
    requested_types: IndexSet<Name>,
    /// The result keys that were dropped, with the object types that they were dropped for.
    excluded: IndexMap<Name, IndexSet<Name>>,
}
impl Collected {
    /// Records that the key was dropped for these object types.
    fn exclude(&mut self, key: &Name, types: &MaskedSet<Name>) {
        self.excluded.entry(key.clone()).or_default().extend(types.iter().cloned());
    }
}

impl ExecutionSelectionSet {
    /// Selections of a plan, narrowed to a type that they can be spread on.
    ///
    /// `plan` is the plan that the selections belong to. Without it `project_owned` fails. Fails if
    /// `type_name` is not a composite type or no object can have both it and the parent type of
    /// the selections.
    pub fn create(
        plan_context: &PlanContext,
        type_name: &str,
        selection_set: Arc<SelectionSet>,
        plan: Option<Arc<QueryPlan>>,
    ) -> Result<Self, Throwable> {
        let schema = &plan_context.collect.schema;
        let names = Context {
            variables: plan_context.collect.variables.clone(),
            fragments: Default::default(),
            schema: schema.clone(),
        };
        let type_name = names.composite_type(type_name)?.clone();
        if !schema.rels().is_spreadable(&selection_set.parent_type, &type_name)? {
            let message = format!("Selections on `{}` cannot be projected to `{type_name}`", selection_set.parent_type);
            return Err(illegal(message));
        }
        let ctx = Ctx { plan_context: plan_context.clone(), names: Arc::new(names), plan };
        Self::new(Arc::new(ctx), type_name, selection_set, true)
    }

    /// Collects the fields of `source` and narrows them to `type_name`.
    fn new(
        ctx: Arc<Ctx>,
        type_name: Name,
        source: Arc<SelectionSet>,
        requests_base_type: bool,
    ) -> Result<Self, Throwable> {
        let possible = ctx.names.schema.rels().possible_object_types(&source.parent_type)?.clone();
        let mut collected = Collected::default();
        let place = Place { current_type: &source.parent_type, possible, constraints: Constraints::Unconstrained };
        ctx.collect(&source, place, requests_base_type, &mut Vec::new(), &mut collected)?;
        Self::with_collected(ctx, type_name, source, requests_base_type, Arc::new(collected))
    }
    /// A view of fields that were collected already, narrowed to `type_name`.
    fn with_collected(
        ctx: Arc<Ctx>,
        type_name: Name,
        source: Arc<SelectionSet>,
        requests_base_type: bool,
        collected: Arc<Collected>,
    ) -> Result<Self, Throwable> {
        let mut fields = Vec::new();
        for field in &collected.fields {
            if ctx.is_spreadable_to(field, &type_name)? {
                fields.push(field.clone());
            }
        }
        Ok(Self { ctx, type_name, source, requests_base_type, collected, fields: Arc::new(fields) })
    }

    /// Whether some object can have both types.
    fn is_spreadable(&self, a: &str, b: &str) -> Result<bool, Throwable> {
        self.ctx.names.schema.rels().is_spreadable(a, b)
    }

    /// Whether `@skip` or `@include` dropped a selection of this level that applies to the type.
    pub(crate) fn has_conditionally_excluded(&self) -> bool {
        self.excluded_keys().next().is_some()
    }
    /// The result keys that were dropped for an object type that the type of this view can have.
    fn excluded_keys(&self) -> impl Iterator<Item = &Name> {
        let applies = |name: &Name| self.is_spreadable(name, &self.type_name).unwrap_or(false);
        self.collected.excluded.iter().filter(move |(_, types)| types.iter().any(applies)).map(|(key, _)| key)
    }

    /// The part that the current resolver is responsible for, see `project_owned_selections`.
    ///
    /// Fails if this was created without its plan.
    pub fn project_owned(&self, registry: &DispatcherRegistry, resolver_type: ResolverType) -> Result<Self, Throwable> {
        let plan = self.ctx.plan.as_ref().ok_or_else(|| {
            illegal("Execution-backed selections require their source query plan for ownership projection".into())
        })?;
        let is_object = self.schema().schema().get_object(&self.type_name).is_some();
        let object_type = Some(&self.type_name).filter(|_| is_object);
        let context = &self.ctx.plan_context;
        let plan = Arc::new(project_owned_plan(plan, context, &self.source, object_type, registry, resolver_type)?);
        let ctx =
            Ctx { plan_context: context.for_plan(&plan), names: self.ctx.names.clone(), plan: Some(plan.clone()) };
        Self::new(Arc::new(ctx), self.type_name.clone(), plan.selection_set.clone(), self.requests_base_type)
    }

    /// The first field that `matches` and is selected for every value of this type.
    fn find(&self, type_name: &str, matches: impl Fn(&PlanField) -> bool) -> Result<Option<&PlanField>, Throwable> {
        let type_name = self.ctx.names.composite_type(type_name)?;
        for field in self.fields.iter().filter(|field| matches(field)) {
            if self.ctx.is_selectable_on(field, type_name)? {
                return Ok(Some(field));
            }
        }
        Ok(None)
    }
    /// The first field with this result key that is selected for every value of this type.
    fn find_by_result_key(&self, type_name: &str, key: &str) -> Result<Option<&PlanField>, Throwable> {
        self.find(type_name, |field| field.field.result_key == key)
    }

    /// The selections below all fields that match, as one selection set.
    fn subselections(
        &self,
        type_name: &str,
        subselection_type: &Name,
        matches: impl Fn(&PlanField) -> bool,
    ) -> Result<Self, Throwable> {
        let type_name = self.ctx.names.composite_type(type_name)?;
        if !self.is_spreadable(&self.type_name, type_name)? {
            return Err(self.not_spreadable(type_name));
        }
        let mut merged = SelectionSet::new(subselection_type.clone(), Vec::new());
        let mut is_selected = false;
        for field in self.fields.iter().filter(|field| matches(field)) {
            if !self.ctx.is_selectable_on(field, type_name)? {
                continue;
            }
            is_selected = true;
            let Some(below) = &field.field.selection_set else { continue };
            merged.selections.extend_from_slice(&below.selections);
            for reference in &below.enclosing_variable_references {
                if !merged.enclosing_variable_references.contains(reference) {
                    merged.enclosing_variable_references.push(reference.clone());
                }
            }
            let excluded = below.conditionally_excluded_coordinates.iter().cloned();
            merged.conditionally_excluded_coordinates.extend(excluded);
        }
        Self::new(self.ctx.clone(), subselection_type.clone(), Arc::new(merged), is_selected)
    }
    /// The error for a type that no object of this selection set can have.
    fn not_spreadable(&self, type_name: &str) -> Throwable {
        illegal(format!("Selections of type {type_name} are not spreadable in type {}", self.type_name))
    }

    /// The fields grouped by their type condition, in the order in which the types first occur.
    fn by_type_condition(&self) -> IndexMap<&Name, Vec<&PlanField>> {
        let mut by_type: IndexMap<&Name, Vec<&PlanField>> = IndexMap::default();
        for field in self.fields.iter() {
            by_type.entry(&field.type_condition).or_default().push(field);
        }
        by_type
    }

    /// The selections as syntax. `keeps_empty` says whether a field stays, with `__typename`, if nothing is left of
    /// the selections below it.
    fn to_ast(&self, keeps_empty: bool) -> Result<Vec<ast::Selection>, Throwable> {
        let mut selections = Vec::new();
        for (type_name, fields) in self.by_type_condition() {
            let mut selection_set = Vec::new();
            for field in fields {
                selection_set.extend(self.to_ast_field(field, keeps_empty)?.map(ast::Selection::Field));
            }
            if !selection_set.is_empty() {
                selections.push(ast::Selection::InlineFragment(inline_fragment(type_name, selection_set)));
            }
        }
        if selections.is_empty() && keeps_empty {
            selections.push(ast::Selection::Field(typename_syntax()));
        }
        Ok(selections)
    }
    /// The field as syntax, with what is left of the selections below it. `None` for a field with
    /// selections of which nothing is left, unless `keeps_empty` is set.
    fn to_ast_field(&self, field: &PlanField, keeps_empty: bool) -> Result<Option<Node<ast::Field>>, Throwable> {
        let Some(below) = &field.field.selection_set else { return Ok(Some(field.field.field.clone())) };
        let below_type = self.ctx.names.subselection_type(&field.type_condition, field.name())?.clone();
        let below = Self::new(self.ctx.clone(), below_type, below.clone(), true)?.to_ast(keeps_empty)?;
        if below.is_empty() {
            return Ok(None);
        }
        let mut syntax = field.field.field.clone();
        syntax.make_mut().selection_set = below;
        Ok(Some(syntax))
    }

    /// The fields as plan selections, in one inline fragment for each type condition. For use below
    /// a field of another plan.
    fn to_plan_selections(&self) -> Result<Arc<SelectionSet>, Throwable> {
        let mut selections = Vec::new();
        for (type_name, fields) in self.by_type_condition() {
            let fields = fields.into_iter().map(|field| Selection::Field(field.field.clone())).collect();
            selections.push(Selection::InlineFragment(InlineFragment {
                selection_set: Arc::new(SelectionSet::new(type_name.clone(), fields)),
                constraints: Constraints::Unconstrained.narrow_to_impls(type_name, self.schema())?,
                variable_references: Vec::new(),
                inline_fragment: Some(inline_fragment(type_name, Vec::new())),
            }));
        }
        let excluded = self.collected.excluded.iter();
        let excluded = excluded.flat_map(|(key, types)| types.iter().map(|name| (name.to_string(), key.to_string())));
        Ok(Arc::new(SelectionSet {
            conditionally_excluded_coordinates: excluded.collect(),
            ..SelectionSet::new(self.type_name.clone(), selections)
        }))
    }
}

/// `... on type_name { selection_set }`
fn inline_fragment(type_name: &Name, selection_set: Vec<ast::Selection>) -> Node<ast::InlineFragment> {
    let type_condition = Some(type_name.clone());
    Node::new(ast::InlineFragment { type_condition, directives: Default::default(), selection_set })
}

/// Where the collection of fields is.
struct Place<'a> {
    /// The parent type of the selections that are collected.
    current_type: &'a Name,
    /// The object types that get here through all fragments around it.
    possible: MaskedSet<Name>,
    /// The constraints of the fragment spreads around it.
    constraints: Constraints,
}

impl Ctx {
    /// Whether the field is selected for every value of this type.
    fn is_selectable_on(&self, field: &PlanField, type_name: &str) -> Result<bool, Throwable> {
        let relation = self.names.schema.rels().relation_unwrapped(&field.type_condition, type_name)?;
        Ok(matches!(relation, GraphQLTypeRelation::Same | GraphQLTypeRelation::WiderThan)
            && !field.constraints.solve(self.names.constraints_ctx_for(type_name)?).is_drop())
    }
    /// Whether the field is selected for some value of this type.
    fn is_spreadable_to(&self, field: &PlanField, type_name: &str) -> Result<bool, Throwable> {
        Ok(self.names.schema.rels().is_spreadable(&field.type_condition, type_name)?
            && !field.constraints.solve(self.names.constraints_ctx_for(type_name)?).is_drop())
    }

    /// Those of `possible` that are also object types of `type_name`.
    fn narrow(&self, possible: &MaskedSet<Name>, type_name: &str) -> Result<MaskedSet<Name>, Throwable> {
        Ok(possible.intersect(self.names.schema.rels().possible_object_types(type_name)?))
    }

    /// Adds the fields of `selection_set` to `into`, going into fragments. `spreads` are the
    /// fragments that the selections are within, and a spread of one of them is skipped.
    ///
    /// A selection that the variables rule out is not added. The result keys in it are recorded as
    /// excluded, as are those that the plan left out. Fails for a spread of a fragment that the plan
    /// does not have.
    fn collect<'a>(
        &'a self,
        selection_set: &'a SelectionSet,
        place: Place<'a>,
        requests_type: bool,
        spreads: &mut Vec<&'a Name>,
        into: &mut Collected,
    ) -> Result<(), Throwable> {
        let Place { current_type, possible, constraints } = place;
        for (type_name, key) in &selection_set.conditionally_excluded_coordinates {
            let types = self.narrow(&possible, self.names.composite_type(type_name)?)?;
            if !types.is_empty() {
                into.exclude(&Name::new(key).map_err(Throwable::from_error)?, &types);
            }
        }
        if requests_type {
            into.requested_types.insert(current_type.clone());
        }
        for selection in &selection_set.selections {
            if selection.constraints().clear_types().solve(self.names.constraints_ctx()).is_drop() {
                self.collect_dropped(current_type, selection, &possible, spreads, into)?;
                continue;
            }
            match selection {
                Selection::Field(field) => into.fields.push(PlanField {
                    type_condition: current_type.clone(),
                    field: field.clone(),
                    constraints: constraints.clone().and(field.constraints.clone()),
                }),
                Selection::InlineFragment(fragment) => {
                    let current_type = self.fragment_type(fragment, current_type)?;
                    let possible = self.narrow(&possible, current_type)?;
                    let place = Place { current_type, possible, constraints: constraints.clone() };
                    self.collect(&fragment.selection_set, place, true, spreads, into)?;
                }
                Selection::FragmentSpread(spread) => {
                    if spreads.contains(&&spread.name) {
                        continue;
                    }
                    let fragment = self.plan_context.collect.fragments.get(&spread.name);
                    let fragment =
                        fragment.ok_or_else(|| illegal(format!("Fragment `{}` is not defined", spread.name)))?;
                    let current_type = self.names.composite_type(&fragment.definition.type_condition)?;
                    let possible = self.narrow(&possible, current_type)?;
                    let constraints = constraints.clone().and(spread.constraints.clone());
                    spreads.push(&spread.name);
                    let place = Place { current_type, possible, constraints };
                    self.collect(&fragment.selection_set, place, true, spreads, into)?;
                    spreads.pop();
                }
            }
        }
        Ok(())
    }

    /// The type condition of the inline fragment, or `current` if it has none.
    fn fragment_type<'a>(&'a self, fragment: &InlineFragment, current: &'a Name) -> Result<&'a Name, Throwable> {
        let condition = fragment.inline_fragment.as_ref().and_then(|fragment| fragment.type_condition.as_ref());
        condition.map_or(Ok(current), |name| self.names.composite_type(name))
    }

    /// Records the fields within a dropped selection. A missing fragment is fine here.
    fn collect_dropped<'a>(
        &'a self,
        current_type: &'a Name,
        selection: &'a Selection,
        possible: &MaskedSet<Name>,
        spreads: &mut Vec<&'a Name>,
        into: &mut Collected,
    ) -> Result<(), Throwable> {
        let (current_type, below, spread) = match selection {
            Selection::Field(field) => {
                into.exclude(&field.result_key, possible);
                return Ok(());
            }
            Selection::InlineFragment(fragment) => {
                (self.fragment_type(fragment, current_type)?, &fragment.selection_set, None)
            }
            Selection::FragmentSpread(spread) => {
                // Upstream never ends for a dropped spread of a cyclic fragment.
                let fragment = self.plan_context.collect.fragments.get(&spread.name);
                let Some(fragment) = fragment.filter(|_| !spreads.contains(&&spread.name)) else { return Ok(()) };
                let current_type = self.names.composite_type(&fragment.definition.type_condition)?;
                (current_type, &fragment.selection_set, Some(&spread.name))
            }
        };
        let possible = self.narrow(possible, current_type)?;
        spreads.extend(spread);
        for selection in &below.selections {
            self.collect_dropped(current_type, selection, &possible, spreads, into)?;
        }
        if spread.is_some() {
            spreads.pop();
        }
        Ok(())
    }
}

/// Selections are equal if they come from the same place in the document. As upstream, the same text
/// elsewhere is different.
impl PartialEq for ExecutionSelectionSet {
    fn eq(&self, other: &Self) -> bool {
        self.type_name == other.type_name
            && self.requests_base_type == other.requests_base_type
            && same_selections(&self.source, &other.source)
            && (Arc::ptr_eq(&self.ctx, &other.ctx) || *self.ctx == *other.ctx)
    }
}
/// Equal if they have the same plan and fragments, and equal schemas and variables.
impl PartialEq for Ctx {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.plan_context.collect, &other.plan_context.collect);
        let same_fragments = Arc::ptr_eq(&a.fragments.map, &b.fragments.map);
        let same_plan = same_optional(&self.plan, &other.plan, Arc::ptr_eq);
        same_plan && same_fragments && a.schema == b.schema && a.variables == b.variables
    }
}
/// Whether both are `None`, or both are `Some` with values that are the `same`.
fn same_optional<T>(a: &Option<T>, b: &Option<T>, same: impl Fn(&T, &T) -> bool) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}
/// Whether two selection sets of plans come from the same syntax and have the same constraints and
/// child plans.
fn same_selections(a: &Arc<SelectionSet>, b: &Arc<SelectionSet>) -> bool {
    let same_selection = |(a, b): (&Selection, &Selection)| match (a, b) {
        (Selection::Field(a), Selection::Field(b)) => {
            Arc::ptr_eq(a, b)
                || a.field.ptr_eq(&b.field)
                    && a.constraints == b.constraints
                    && a.child_plans == b.child_plans
                    && same_optional(&a.selection_set, &b.selection_set, same_selections)
        }
        (Selection::InlineFragment(a), Selection::InlineFragment(b)) => {
            a.constraints == b.constraints
                && same_selections(&a.selection_set, &b.selection_set)
                && same_optional(&a.inline_fragment, &b.inline_fragment, Node::ptr_eq)
        }
        (Selection::FragmentSpread(a), Selection::FragmentSpread(b)) => {
            a.name == b.name && a.constraints == b.constraints
        }
        _ => false,
    };
    Arc::ptr_eq(a, b)
        || a.parent_type == b.parent_type
            && a.selections.len() == b.selections.len()
            && a.selections.iter().zip(&b.selections).all(same_selection)
            && a.enclosing_variable_references == b.enclosing_variable_references
            && a.conditionally_excluded_coordinates == b.conditionally_excluded_coordinates
}

impl EngineSelectionSet for ExecutionSelectionSet {
    fn type_name(&self) -> &str {
        &self.type_name
    }
    fn schema(&self) -> &EngineSchema {
        &self.ctx.names.schema
    }
    fn variables(&self) -> Result<JsonMap, Throwable> {
        Ok((*self.ctx.names.variables).clone())
    }
    fn selections(&self) -> Vec<EngineSelection> {
        self.fields.iter().map(PlanField::to_engine_selection).collect()
    }
    fn conditionally_excluded_result_keys(&self) -> IndexSet<String> {
        self.excluded_keys().map(|key| key.to_string()).collect()
    }
    fn traversable_selections(&self) -> Vec<EngineSelection> {
        let names = &self.ctx.names;
        let traversable = self.fields.iter().filter(|field| {
            let definition = names.field_definition(&field.type_condition, field.name());
            definition.is_some_and(|definition| names.composite_output(&definition.ty).is_some())
        });
        traversable.map(PlanField::to_engine_selection).collect()
    }

    fn to_selection_set(&self) -> Result<Vec<ast::Selection>, Throwable> {
        self.to_ast(false)
    }
    fn to_executable_selection_set(&self) -> Result<Vec<ast::Selection>, Throwable> {
        self.to_ast(true)
    }

    fn add_variables(&self, variables: &JsonMap) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let Ctx { plan_context, names, plan } = &*self.ctx;
        let all = Arc::new(names.add_variables(variables)?);
        let mut plan_context = plan_context.clone();
        plan_context.collect.variables = all.clone();
        let names = Context { variables: all, fragments: Default::default(), schema: names.schema.clone() };
        let ctx = Arc::new(Ctx { plan_context, names: Arc::new(names), plan: plan.clone() });
        Ok(Arc::new(Self::new(ctx, self.type_name.clone(), self.source.clone(), self.requests_base_type)?))
    }

    fn to_fragment(&self) -> Result<Fragment, Throwable> {
        Ok(Fragment::new(to_document(self)?, self.variables()?))
    }

    fn to_nodelike_selection_set(
        &self,
        node_field_name: &str,
        arguments: &[Node<Argument>],
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let query = self.ctx.names.query_type_for_node(&self.type_name)?;
        let mut selections = Vec::new();
        if !self.is_empty() {
            let name = Name::new(node_field_name).map_err(Throwable::from_error)?;
            let field = ast::Field {
                alias: None,
                name: name.clone(),
                arguments: arguments.to_vec(),
                directives: Default::default(),
                selection_set: self.to_selection_set()?,
            };
            let field = Field::without_plans(name, Node::new(field), Some(self.to_plan_selections()?));
            selections.push(Selection::Field(Arc::new(field)));
        }
        let requests_type = !selections.is_empty();
        let source = Arc::new(SelectionSet::new(query.clone(), selections));
        Ok(Arc::new(Self::new(self.ctx.clone(), query, source, requests_type)?))
    }

    fn print_as_field_set(&self) -> Result<String, Throwable> {
        let selections = self.to_selection_set()?;
        let printed = selections.iter().map(|selection| selection.serialize().no_indent().to_string());
        Ok(printed.collect::<Vec<_>>().join("\n"))
    }

    fn contains_field(&self, type_name: &str, field: &str) -> Result<bool, Throwable> {
        Ok(self.find(type_name, |selected| selected.name() == field)?.is_some())
    }
    fn contains_selection(&self, type_name: &str, selection_name: &str) -> Result<bool, Throwable> {
        Ok(self.find_by_result_key(type_name, selection_name)?.is_some())
    }
    fn resolve_selection(&self, type_name: &str, selection_name: &str) -> Result<EngineSelection, Throwable> {
        let selection = self.find_by_result_key(type_name, selection_name)?;
        selection.map(PlanField::to_engine_selection).ok_or_else(|| no_selection(selection_name))
    }

    fn requests_type(&self, type_name: &str) -> Result<bool, Throwable> {
        let names = &self.ctx.names;
        let type_name = names.composite_type(type_name)?;
        for requested in &self.collected.requested_types {
            let relation = names.schema.rels().relation_unwrapped(requested, type_name)?;
            if matches!(relation, GraphQLTypeRelation::Same | GraphQLTypeRelation::NarrowerThan)
                && self.is_spreadable(requested, &self.type_name)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn selection_set_for_field(&self, type_name: &str, field: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let below = self.ctx.names.subselection_type(type_name, field)?;
        Ok(Arc::new(self.subselections(type_name, below, |selected| selected.name() == field)?))
    }
    fn selection_set_for_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let field = self.resolve_selection(type_name, selection_name)?.field_name;
        let below = self.ctx.names.subselection_type(type_name, &field)?;
        Ok(Arc::new(self.subselections(type_name, below, |selected| selected.field.result_key == selection_name)?))
    }
    fn selection_set_for_type(&self, type_name: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let type_name = self.ctx.names.composite_type(type_name)?;
        if *type_name == self.type_name {
            return Ok(Arc::new(self.clone()));
        }
        if !self.is_spreadable(&self.type_name, type_name)? {
            return Err(self.not_spreadable(type_name));
        }
        Ok(Arc::new(Self::with_collected(
            self.ctx.clone(),
            type_name.clone(),
            self.source.clone(),
            self.requests_base_type,
            self.collected.clone(),
        )?))
    }

    fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
    fn is_transitively_empty(&self) -> Result<bool, Throwable> {
        let names = &self.ctx.names;
        let mut seen = IndexSet::default();
        for field in self.fields.iter() {
            let (type_name, name) = (&field.type_condition, field.name());
            if !seen.insert(name) {
                continue;
            }
            let definition = names.field_definition(type_name, name);
            let is_leaf = definition.is_none_or(|definition| names.composite_output(&definition.ty).is_none());
            if is_leaf || !self.selection_set_for_field(type_name, name)?.is_transitively_empty()? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn arguments_of_selection(&self, type_name: &str, selection_name: &str) -> Result<Option<JsonMap>, Throwable> {
        let Some(field) = self.find_by_result_key(type_name, selection_name)? else { return Ok(None) };
        let names = &self.ctx.names;
        let definition = names.field_definition(type_name, field.name());
        let definition =
            definition.ok_or_else(|| illegal(format!("Field {type_name}.{} is not defined", field.name())))?;
        let arguments = &field.field.field.arguments;
        argument_values(names.schema.schema(), &definition.arguments, arguments, &names.variables).map(Some)
    }
    fn field_directives_of_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Option<Arc<dyn FieldDirectives>>, Throwable> {
        let field = self.find_by_result_key(type_name, selection_name)?;
        Ok(field.map(|field| FieldSelectionDirectives::of(&field.field.field, &self.ctx.names)))
    }

    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool {
        let other: &dyn Any = other;
        other.downcast_ref::<Self>().is_some_and(|other| self == other)
    }
}
