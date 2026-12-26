//! Finds out what is needed of each object before its resolver is called.
//!
//! A selective resolver leaves out what it is not asked for. The client's selections are not enough to ask for,
//! because resolvers and access checks require fields too, of objects anywhere in the operation. [`NeededFields`]
//! goes through the plan of an operation and through all plans that it can lead to, and writes down which fields
//! each of them reads from which object. It has one [`NeededObject`] for each path of fields, so all items of a
//! list share theirs.
//!
//! What depends on data is not known yet. If the type of an object is open, the fields for all its types are needed.
//! A field with `@skip` or `@include` is needed if the value of the variable comes from another resolver. An argument
//! with such a variable cannot be asked for at all.
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use apollo_compiler::ast;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::IllegalStateException;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::{argument_values, coerce_variable_values};

use crate::api::engine_object_data::{EngineObject, RootFieldReference};
use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::api::JsonMap;
use crate::runtime::constraints::{is_conditional_directive, Ctx};
use crate::runtime::execution::field_helpers::ResolverSelections;
use crate::runtime::execution::parameters::{
    ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters, PlanParameters,
};
use crate::runtime::execution::variable_inliner::VariableInliner;
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::query_plan::{Field, QueryPlan, QueryPlanIndex, Selection, SelectionSet};
use crate::runtime::select::typename_syntax;
use crate::runtime::value::Outcome;

/// How many levels below a resolver it is told about. Deeper objects have resolvers of their own, and syntax that is
/// nested without a limit could overflow the stack.
const MAX_LEVELS: usize = 100;

/// How many fields a resolver is told about. The same field on two types is written twice, with everything below it, so
/// a query of a kilobyte could stand for billions.
pub(crate) const MAX_TOLD_FIELDS: usize = 50_000;

/// The name of a field, and its alias if that is another one. Each alias has a result of its own.
type FieldKey = (Name, Option<Name>);
fn key(name: &Name, alias: Option<&Name>) -> FieldKey {
    (name.clone(), alias.filter(|alias| *alias != name).cloned())
}

/// The objects of an operation, or of a query that a resolver runs, with the fields that are read from them.
pub struct NeededFields {
    /// The root of the operation is the first one.
    objects: Vec<NeededObject>,
    /// The object of the query type, which every plan can read from. The root if that has this type.
    query: usize,
}

/// What is read from the objects at one place of the operation.
#[derive(Default)]
struct NeededObject {
    /// The object with the field that leads here, for `@parent`.
    parent: Option<usize>,
    fields: IndexMap<FieldKey, NeededField>,
    /// The arguments that the resolver of the object is told for each field that has some, by the name of the field
    /// and the type of the object. An object has one value for a field, so only the first ones count. Those are of the
    /// operation, if it selects the field.
    arguments: HashMap<(Name, Name), JsonMap>,
    /// What the resolver of the object was told.
    told: ResolverSelections,
}

/// A field that is read from an object.
#[derive(Default)]
struct NeededField {
    occurrences: Vec<Occurrence>,
    /// The object that it leads to, if it has selections.
    object: Option<usize>,
}

/// The coerced arguments of a field for each type that the object can have there. The types can have other defaults
/// than their interface. Empty if the field has no arguments.
type ArgumentsByType = Vec<(Name, JsonMap)>;

/// A place that selects a field.
struct Occurrence {
    /// The type that the field is selected on.
    on: Name,
    /// The field without `@skip` and `@include`, and with values in place of variables if they are known.
    syntax: Node<ast::Field>,
    /// The coerced arguments. `None` if they depend on data, so that nobody can be told about them yet.
    arguments: Option<ArgumentsByType>,
    /// The plan that selects the field.
    plan: Arc<QueryPlan>,
    /// The variables that the plan is executed with here. `None` if one of them depends on data.
    variables: Option<Arc<JsonMap>>,
    /// Whether the field is selected through a `@parent` field, and not where the object itself is selected.
    is_through_parent: bool,
}

/// Selections that still have to be looked at.
#[derive(Clone)]
struct Todo {
    object: usize,
    set: Arc<SelectionSet>,
    plan: Arc<QueryPlan>,
    /// The variables of the plan. `None` if one of them depends on data.
    variables: Option<Arc<JsonMap>>,
    is_through_parent: bool,
}

impl NeededFields {
    /// The object that the current field is on, with what is needed of the objects around and below it.
    ///
    /// They are worked out when the first field of an operation asks for them. `None` if no plan has the object,
    /// which should not happen.
    fn at(field: &ExecutionParameters) -> Outcome<Option<(Arc<Self>, usize)>> {
        let mut path = Vec::new();
        let Some((root, is_below_query)) = path_to_root(field, &mut path) else { return Ok(None) };
        let known = &root.plan.needed_fields;
        let needed = match known.get() {
            Some(needed) => needed.clone(),
            None => {
                let new = Arc::new(Builder::build(root)?);
                known.get_or_init(|| new).clone()
            }
        };
        let start = if is_below_query { needed.query } else { 0 };
        let object = path.iter().rev().try_fold(start, |object, key| needed.objects[object].fields.get(key)?.object);
        Ok(object.map(|object| (needed, object)))
    }

    /// Whether everything that is needed of the object is selected in this plan, where the object is.
    ///
    /// The same plan with other variables does not count, because they can include other fields.
    fn is_selected_in(&self, object: usize, plan: &PlanParameters) -> bool {
        let variables = &plan.coerced_variables;
        let is_here = |other: &Occurrence| {
            let has_same_variables = other
                .variables
                .as_ref()
                .is_some_and(|other| Arc::ptr_eq(other, variables) || (other.is_empty() && variables.is_empty()));
            Arc::ptr_eq(&other.plan, &plan.query_plan) && has_same_variables && !other.is_through_parent
        };
        let mut todo = vec![object];
        while let Some(object) = todo.pop() {
            for field in self.objects[object].fields.values() {
                if !field.occurrences.iter().all(is_here) {
                    return false;
                }
                todo.extend(field.object);
            }
        }
        true
    }
}

/// What the resolver of a field is told: everything that is needed of the object that the field leads to.
pub struct Told {
    needed: Arc<NeededFields>,
    object: usize,
}
impl Told {
    /// For the field with these parameters.
    pub fn new(field: &ExecutionParameters) -> Outcome<Option<Self>> {
        let Some((needed, object)) = NeededFields::at(field)? else { return Ok(None) };
        let collected = field.field()?;
        let field = needed.objects[object].fields.get(&key(collected.field_name(), collected.alias()));
        let object = field.and_then(|field| field.object);
        Ok(object.map(|object| Self { needed, object }))
    }

    /// What was told before, for the other items of a list.
    pub fn known(&self) -> &ResolverSelections {
        &self.needed.objects[self.object].told
    }

    /// The selections on `type_name`, as syntax without variables and fragments.
    ///
    /// `None` if all of them are selected on the field in its own plan, so that the syntax there is enough. Fails if
    /// there are more than [`MAX_TOLD_FIELDS`].
    pub fn selections(&self, field: &ExecutionParameters, type_name: &Name) -> Outcome<Option<Vec<ast::Selection>>> {
        if self.needed.is_selected_in(self.object, &field.plan) {
            return Ok(None);
        }
        self.syntax(field, self.object, type_name, MAX_LEVELS, &mut 0).map(Some)
    }

    /// `written` counts the fields so far.
    fn syntax(
        &self,
        field: &ExecutionParameters,
        object: usize,
        type_name: &Name,
        levels: usize,
        written: &mut usize,
    ) -> Outcome<Vec<ast::Selection>> {
        let schema = field.schema().schema();
        let NeededObject { fields, arguments, .. } = &self.needed.objects[object];
        let mut selections = Vec::new();
        for ((name, _), needed) in fields {
            #[cfg(test)]
            if field.request.probe.forgotten.contains(name.as_str()) {
                continue;
            }
            let mut by_type = IndexMap::default();
            for occurrence in &needed.occurrences {
                let told = |object_type: &Name| arguments.get(&(name.clone(), object_type.clone()));
                let (syntax, on) = match &occurrence.arguments {
                    Some(own) => {
                        let same = own.iter().filter(|(object_type, own)| told(object_type) == Some(own));
                        let same: Vec<_> = same.map(|(object_type, _)| object_type.clone()).collect();
                        let is_all = same.len() == own.len();
                        (Some(occurrence.syntax.clone()), if is_all { vec![occurrence.on.clone()] } else { same })
                    }
                    // The variables of the plan that runs now have values already.
                    None if Arc::ptr_eq(&occurrence.plan, &field.plan.query_plan) => {
                        let variables = &field.plan.coerced_variables;
                        let known = with_values(field, &occurrence.on, &occurrence.syntax, variables);
                        let is_told = arguments.keys().any(|(told, _)| told == name);
                        (known.filter(|_| !is_told).map(|(syntax, _)| syntax), vec![occurrence.on.clone()])
                    }
                    None => (None, Vec::new()),
                };
                let Some(syntax) = syntax else { continue };
                for on in on {
                    by_type.entry(on).or_insert_with(|| syntax.clone());
                }
            }
            for (on, syntax) in &by_type {
                // The field of an interface is also that of the types that implement it.
                if by_type.keys().any(|other| schema.is_subtype(other, on)) {
                    continue;
                }
                *written += 1;
                if *written > MAX_TOLD_FIELDS {
                    let message = format!("More than {MAX_TOLD_FIELDS} fields are needed below a selective resolver");
                    return Err(IllegalStateException(message).into());
                }
                let mut syntax = syntax.clone();
                // Another type can have a field with this name that is an object, while this one has nothing below it.
                if let Some(below) = needed.object.filter(|_| !syntax.selection_set.is_empty()) {
                    let mut selections = match schema.type_field(on, name) {
                        Ok(definition) if levels > 0 => {
                            self.syntax(field, below, definition.ty.inner_named_type(), levels - 1, written)?
                        }
                        _ => Vec::new(),
                    };
                    if selections.is_empty() {
                        selections.push(ast::Selection::Field(typename_syntax()));
                    }
                    syntax.make_mut().selection_set = selections;
                }
                let syntax = ast::Selection::Field(syntax);
                selections.push(match on == type_name {
                    true => syntax,
                    false => ast::Selection::InlineFragment(Node::new(ast::InlineFragment {
                        type_condition: Some(on.clone()),
                        directives: Default::default(),
                        selection_set: vec![syntax],
                    })),
                });
            }
        }
        Ok(selections)
    }
}

/// What a selective resolver knew about the arguments of a field of its object.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToldArguments {
    /// The object is not from a selective resolver, the field has no arguments, or the resolver was told these.
    These,
    /// The resolver was told others. The object has one value for a field, which is not the one for these arguments.
    Others,
    /// The resolver was not told about the field, because its arguments depend on data.
    None,
}
impl ToldArguments {
    /// For the current field with its coerced arguments.
    pub fn of(field: &ExecutionParameters, arguments: &JsonMap) -> Outcome<Self> {
        if arguments.is_empty() || !is_from_selective_resolver(field)? {
            return Ok(Self::These);
        }
        let Some((needed, object)) = NeededFields::at(field)? else { return Ok(Self::These) };
        let place = (field.field()?.field_name().clone(), field.step_info.object_type()?.name.clone());
        Ok(match needed.objects[object].arguments.get(&place) {
            Some(told) if told == arguments => Self::These,
            Some(_) => Self::Others,
            None => Self::None,
        })
    }
}

/// Whether the object that the field is on, or the one around it that it came with, is from a selective resolver.
fn is_from_selective_resolver(field: &ExecutionParameters) -> Outcome<bool> {
    let registry = &field.request.dispatcher_registry;
    let mut place = field;
    loop {
        if let Some(reference) = as_object_data(&place.source).as_ref().and_then(LazyEngineObjectData::of) {
            return Ok(leads_to_selective_resolver(field, reference));
        }
        // To the field that leads to the object, over the plans that are executed on it.
        place = loop {
            match &place.origin {
                ExecutionOrigin::Root => return Ok(false),
                ExecutionOrigin::ObjectTraversal(field) => break field,
                ExecutionOrigin::ChildQueryPlan(field, ChildQueryPlanTarget::ResolvedFieldObjectResult { .. }) => {
                    break field
                }
                ExecutionOrigin::Field(parameters) | ExecutionOrigin::ChildQueryPlan(parameters, _) => {
                    place = parameters;
                }
            }
        };
        let resolver = registry.field_resolver(&place.step_info.object_type()?.name, place.field()?.field_name());
        if let Some(resolver) = resolver {
            return Ok(resolver.is_selective());
        }
    }
}

/// Whether a selective resolver gave the object that a resolved reference stands for. A root field can give a reference
/// too, so this goes to the last one, or once around if they lead in a circle.
fn leads_to_selective_resolver(field: &ExecutionParameters, mut reference: LazyEngineObjectData) -> bool {
    let registry = &field.request.dispatcher_registry;
    let mut seen = Vec::new();
    loop {
        let root_field = match reference {
            LazyEngineObjectData::Node(node) => {
                let resolver = registry.node_resolver(&node.object_type().name);
                return resolver.is_some_and(|resolver| resolver.is_selective());
            }
            LazyEngineObjectData::RootField(root_field) => root_field,
        };
        if !seen.iter().any(|seen| Arc::ptr_eq(seen, &root_field)) {
            if let Some(next) = root_field.resolved().as_ref().and_then(LazyEngineObjectData::of) {
                seen.push(root_field);
                reference = next;
                continue;
            }
        }
        let schema = field.request.full_schema.schema();
        let mut on = schema.schema_definition.query.as_ref().map(|query| &query.name);
        let Some((name, namespaces)) = root_field.root_field_path().split_last() else { return false };
        for namespace in namespaces {
            on = on.and_then(|on| Some(schema.type_field(on, namespace).ok()?.ty.inner_named_type()));
        }
        let resolver = on.and_then(|on| registry.field_resolver(on, name));
        return resolver.is_some_and(|resolver| resolver.is_selective());
    }
}

/// The root of the operation, or of the query of a resolver, that the current field is in. `path` gets the fields
/// from the current object up to the root, or up to the query type. The result says whether it was the query type.
fn path_to_root<'a>(
    field: &'a ExecutionParameters,
    path: &mut Vec<FieldKey>,
) -> Option<(&'a ExecutionParameters, bool)> {
    let mut place = field;
    let mut is_below_query = false;
    loop {
        let from = match &place.origin {
            ExecutionOrigin::Root => return Some((place, is_below_query)),
            ExecutionOrigin::Field(object) => {
                place = object;
                continue;
            }
            ExecutionOrigin::ObjectTraversal(field) => field,
            ExecutionOrigin::ChildQueryPlan(from, target) => {
                use ChildQueryPlanTarget::*;
                if matches!(target, IsolatedRootResults { .. } | ExplicitObjectResult(_)) {
                    return Some((place, is_below_query));
                }
                let is_on_query = place.is_query_type(place.plan.query_plan.parent_type());
                is_below_query |= is_on_query && !matches!(target, CurrentObjectResult);
                if !matches!(target, ResolvedFieldObjectResult { .. }) {
                    place = from;
                    continue;
                }
                from
            }
        };
        if !is_below_query {
            let field = from.field.as_ref()?;
            path.push(key(field.field_name(), field.alias()));
        }
        place = from;
    }
}

/// The field with these variables in its arguments and directives, and its coerced arguments. `None` if an argument
/// is not valid, which is an error where the field is executed.
fn with_values(
    parameters: &ExecutionParameters,
    on: &Name,
    field: &Node<ast::Field>,
    variables: &Arc<JsonMap>,
) -> Option<(Node<ast::Field>, JsonMap)> {
    let schema = parameters.schema();
    let argument_definitions = schema.schema().type_field(on, &field.name).ok()?.arguments.clone();
    let arguments = argument_values(schema.schema(), &argument_definitions, &field.arguments, variables).ok()?;
    let inliner = VariableInliner { schema: schema.clone(), variables: variables.clone(), argument_definitions };
    Some((inliner.field(field).ok()?, arguments))
}

/// Goes through the plan of an operation and those that it leads to.
struct Builder<'a> {
    /// The root of the operation.
    root: &'a ExecutionParameters,
    needed: NeededFields,
    /// Finds the required plans.
    index: QueryPlanIndex,
    /// The plans of access checks that are in the index. Adding one again would make the next lookup slow.
    added: HashSet<RequiredSelectionSetId>,
    /// In order, so that the operation comes first on each object.
    todo: VecDeque<Todo>,
    /// The selection sets that were added to an object, by the object and the addresses of the set and its variables.
    /// Keeping them also keeps the addresses from being used again.
    seen: HashMap<(usize, usize, usize), (Arc<SelectionSet>, Option<Arc<JsonMap>>)>,
    /// For all plans without variables.
    no_variables: Arc<JsonMap>,
}
impl<'a> Builder<'a> {
    fn build(root: &'a ExecutionParameters) -> Outcome<NeededFields> {
        let plan = &root.plan.query_plan;
        let mut objects = vec![NeededObject::default()];
        if !root.is_query_type(plan.parent_type()) {
            objects.push(NeededObject::default());
        }
        let needed = NeededFields { query: objects.len() - 1, objects };
        let mut builder = Self {
            root,
            needed,
            index: plan.index(),
            added: HashSet::new(),
            todo: VecDeque::new(),
            seen: HashMap::new(),
            no_variables: Arc::default(),
        };
        builder.todo.push_back(Todo {
            object: 0,
            set: plan.selection_set.clone(),
            plan: plan.clone(),
            variables: Some(root.plan.coerced_variables.clone()),
            is_through_parent: false,
        });
        while let Some(todo) = builder.todo.pop_front() {
            builder.add_selections(todo)?;
        }
        Ok(builder.needed)
    }

    /// Adds a plan that is executed on this object, or on the query type, with those for its variables. `arguments`
    /// are those of the field that requires it, if they are known.
    fn add_plan(&mut self, object: usize, plan: &Arc<QueryPlan>, arguments: Option<&JsonMap>) {
        let mut plans = vec![plan.clone()];
        while let Some(plan) = plans.pop() {
            let is_on_query = self.root.is_query_type(plan.parent_type());
            plans.extend(plan.child_plan_ids.iter().filter_map(|id| self.index.get(id)).cloned());
            let object = if is_on_query { self.needed.query } else { object };
            let (set, variables) = (plan.selection_set.clone(), self.variables(&plan, arguments));
            self.todo.push_back(Todo { object, set, plan, variables, is_through_parent: false });
        }
    }
    /// The variables of a plan, if they are known.
    fn variables(&self, plan: &QueryPlan, arguments: Option<&JsonMap>) -> Option<Arc<JsonMap>> {
        if plan.variables_resolvers.is_empty() {
            return Some(self.no_variables.clone());
        }
        let mut values = JsonMap::new();
        for resolver in &plan.variables_resolvers {
            values.extend(resolver.known_values(arguments?)?);
        }
        coerce_variable_values(self.root.schema().schema(), &plan.variable_definitions, &values).ok().map(Arc::new)
    }

    /// Adds the fields of a selection set, with the fragments in it, and what each of them leads to.
    fn add_selections(&mut self, todo: Todo) -> Outcome<()> {
        let context = Ctx { variables: todo.variables.as_deref(), parent_types: None };
        let address = todo.variables.as_ref().map_or(0, |variables| Arc::as_ptr(variables) as usize);
        let mut sets = vec![todo.set.clone()];
        while let Some(set) = sets.pop() {
            let place = (todo.object, Arc::as_ptr(&set) as usize, address);
            if self.seen.insert(place, (set.clone(), todo.variables.clone())).is_some() {
                continue;
            }
            // The last one is taken first.
            let mut fragments = Vec::new();
            for selection in &set.selections {
                if selection.constraints().solve(context).is_drop() {
                    continue;
                }
                match selection {
                    Selection::Field(field) => self.add_field(&todo, &set.parent_type, field)?,
                    Selection::InlineFragment(fragment) => fragments.push(fragment.selection_set.clone()),
                    Selection::FragmentSpread(spread) => {
                        let fragment = todo.plan.fragments.get(&spread.name);
                        fragments.extend(fragment.map(|fragment| fragment.selection_set.clone()));
                    }
                }
            }
            sets.extend(fragments.into_iter().rev());
        }
        Ok(())
    }

    fn add_field(&mut self, todo: &Todo, on: &Name, field: &Field) -> Outcome<()> {
        let schema = self.root.schema();
        let Ok(definition) = schema.schema().type_field(on, &field.field.name) else { return Ok(()) };
        let mut syntax = field.field.clone();
        syntax.make_mut().directives.retain(|directive| !is_conditional_directive(directive));
        // Without variables, it does not matter that they are not known. Those of the fields below only matter there.
        let has_variables = {
            let mut own = syntax.clone();
            own.make_mut().selection_set.clear();
            !collect_variable_references(AstNode::Field(&own)).is_empty()
        };
        let variables = todo.variables.clone().or_else(|| (!has_variables).then(|| self.no_variables.clone()));
        let known = variables.as_ref().and_then(|variables| with_values(self.root, on, &syntax, variables));
        let mut by_type = ArgumentsByType::new();
        if let Some(variables) = variables.filter(|_| known.is_some() && !definition.arguments.is_empty()) {
            for object_type in schema.rels().possible_object_types(on)?.iter() {
                let Ok(own) = schema.schema().type_field(object_type, &field.field.name) else { continue };
                // If they are not valid for this type, the field fails where it is executed.
                if let Ok(own) = argument_values(schema.schema(), &own.arguments, &syntax.arguments, &variables) {
                    by_type.push((object_type.clone(), own));
                }
            }
        }
        let (syntax, arguments) = match known {
            Some((syntax, arguments)) => (syntax, Some(arguments)),
            None => (syntax, None),
        };

        for child in &field.child_plans {
            let Some(plan) = self.index.get(&child.required_selection_set_id).cloned() else { continue };
            // What a checker reads is not checked.
            if !(todo.plan.is_for_checker && plan.is_for_checker) {
                let own = by_type.iter().find(|(object_type, _)| object_type == plan.parent_type());
                self.add_plan(todo.object, &plan, own.map(|(_, own)| own).or(arguments.as_ref()));
            }
        }
        let below = |object, set: &Arc<SelectionSet>, is_through_parent| Todo {
            object,
            set: set.clone(),
            is_through_parent,
            ..todo.clone()
        };
        if is_parent_field(definition) {
            let parent = self.needed.objects[todo.object].parent;
            self.todo.extend(parent.zip(field.selection_set.as_ref()).map(|(parent, set)| below(parent, set, true)));
            return Ok(());
        }

        let next = self.needed.objects.len();
        let here = &mut self.needed.objects[todo.object];
        for (object_type, own) in &by_type {
            here.arguments.entry((field.field.name.clone(), object_type.clone())).or_insert_with(|| own.clone());
        }
        let needed = here.fields.entry(key(&field.field.name, field.field.alias.as_ref())).or_default();
        needed.occurrences.push(Occurrence {
            on: on.clone(),
            syntax,
            arguments: arguments.map(|_| by_type),
            plan: todo.plan.clone(),
            variables: todo.variables.clone(),
            is_through_parent: todo.is_through_parent,
        });
        let Some(set) = &field.selection_set else { return Ok(()) };
        let object = *needed.object.get_or_insert(next);
        if object == next {
            self.needed.objects.push(NeededObject { parent: Some(todo.object), ..NeededObject::default() });
        }
        self.todo.push_back(below(object, set, todo.is_through_parent));
        if !todo.plan.is_for_checker {
            for object_type in schema.rels().possible_object_types(definition.ty.inner_named_type())?.iter() {
                for plan in field.field_type_child_plans.plans_for(object_type)? {
                    if plan.required_selection_set_id.is_none_or(|id| self.added.insert(id)) {
                        self.index.add(&plan.index());
                    }
                    self.add_plan(object, &plan, None);
                }
            }
        }
        Ok(())
    }
}
