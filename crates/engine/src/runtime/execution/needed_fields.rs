//! Finds out what is needed of each object before its resolver is called.
//!
//! A selective resolver leaves out what it is not asked for. The client's selections are not enough to ask for,
//! because resolvers and access checks require fields too, of objects anywhere in the operation. [`NeededFields`]
//! goes through the plan of an operation and through all plans that it can lead to, and writes down which fields
//! each of them reads from which object. It has one [`NeededObject`] for each path of fields, so all items of a
//! list share theirs.
//!
//! What depends on data is not known yet. If the type of an object is open, the fields for all its types are needed.
//! A field with `@skip` or `@include` is needed if the value of the variable comes from another resolver. A field with
//! such a variable in an argument has a resolver of its own, which gets the value.
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use apollo_compiler::ast;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node, Schema};
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::query_size::MAX_LEVELS;
use cortenql_graphql::validation::{TOO_DEEP, TOO_LARGE};
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::{argument_values, coerce_variable_values};

use crate::api::required_selection_set::RequiredSelectionSetId;
use crate::api::JsonMap;
use crate::runtime::constraints::{is_conditional_directive, Ctx};
use crate::runtime::execution::field_helpers::ResolverSelections;
use crate::runtime::execution::parameters::{
    ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters, PlanParameters,
};
use crate::runtime::execution::variable_inliner::VariableInliner;
use crate::runtime::query_plan::{Field, QueryPlan, QueryPlanIndex, Selection, SelectionSet};
use crate::runtime::select::typename_syntax;
use crate::runtime::value::Outcome;

/// How many fields a resolver is told about. The same field on two types is written twice, with everything below it, so
/// a query of a kilobyte could stand for billions.
pub(crate) const MAX_TOLD_FIELDS: usize = 50_000;

/// Which field of an object is meant. Each alias has a result of its own.
#[derive(PartialEq, Eq, Hash)]
struct FieldKey {
    name: Name,
    /// `None` if it is the same as the name.
    alias: Option<Name>,
}
impl FieldKey {
    fn new(name: &Name, alias: Option<&Name>) -> Self {
        Self { name: name.clone(), alias: alias.filter(|alias| *alias != name).cloned() }
    }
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

/// A place that selects a field.
struct Occurrence {
    /// The type that the field is selected on.
    on: Name,
    /// The field without `@skip` and `@include`, and with values in place of variables if they are known.
    syntax: Node<ast::Field>,
    /// Whether the variables of the field are known. Nobody can be told about it before.
    is_known: bool,
    /// The plan that selects the field.
    plan: Arc<QueryPlan>,
    /// The variables that the plan is executed with here. `None` if one of them depends on data.
    variables: Option<Arc<JsonMap>>,
    /// Whether the field is selected through a `@parent` field, and not where the object itself is selected.
    is_through_parent: bool,
}

/// The coerced arguments of a field on one object type of an interface. The defaults of each type can differ.
struct ArgumentsOnType {
    object_type: Name,
    arguments: JsonMap,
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

impl Todo {
    /// The same, for other selections.
    fn with_set(&self, set: &Arc<SelectionSet>) -> Self {
        Self { set: set.clone(), ..self.clone() }
    }
}

impl NeededFields {
    /// The object that the current field is on, with what is needed of the objects around and below it.
    ///
    /// They are worked out when the first field of an operation asks for them. `None` if no plan has the object,
    /// which should not happen.
    fn at(field: &ExecutionParameters) -> Outcome<Option<PlaceInNeeded>> {
        let Some(PathToRoot { root, is_below_query, path }) = path_to_root(field) else { return Ok(None) };
        let known = &root.plan.needed_fields;
        let needed = match known.get() {
            Some(needed) => needed.clone(),
            None => {
                let new = Arc::new(Builder::build(root)?);
                known.get_or_init(|| new).clone()
            }
        };
        // From the root down to the object.
        let mut object = if is_below_query { needed.query } else { 0 };
        for key in path.iter().rev() {
            let below = needed.objects[object].fields.get(key).and_then(|field| field.object);
            let Some(below) = below else { return Ok(None) };
            object = below;
        }
        Ok(Some(PlaceInNeeded { needed, object }))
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

/// An object of the needed fields.
struct PlaceInNeeded {
    needed: Arc<NeededFields>,
    /// Its position in `NeededFields::objects`.
    object: usize,
}

/// What the resolver of a field is told: everything that is needed of the object that the field leads to.
pub struct Told {
    needed: Arc<NeededFields>,
    object: usize,
}
impl Told {
    /// For the field with these parameters.
    pub fn new(field: &ExecutionParameters) -> Outcome<Option<Self>> {
        let Some(PlaceInNeeded { needed, object }) = NeededFields::at(field)? else { return Ok(None) };
        let collected = field.field()?;
        let field = needed.objects[object].fields.get(&FieldKey::new(collected.field_name(), collected.alias()));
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
    /// there are more than [`MAX_TOLD_FIELDS`] or [`MAX_LEVELS`].
    pub fn selections(&self, field: &ExecutionParameters, type_name: &Name) -> Outcome<Option<Vec<ast::Selection>>> {
        if self.needed.is_selected_in(self.object, &field.plan) {
            return Ok(None);
        }
        self.selections_on(field, self.object, type_name, MAX_LEVELS, &mut 0).map(Some)
    }

    /// Everything that is needed of `object`, as selections on `type_name`. `levels` says how many more can be below
    /// each other, and `written` counts the fields so far.
    fn selections_on(
        &self,
        field: &ExecutionParameters,
        object: usize,
        type_name: &Name,
        levels: usize,
        written: &mut usize,
    ) -> Outcome<Vec<ast::Selection>> {
        let schema = field.request.active_schema.schema();
        let mut selections = Vec::new();
        let mut names = ResponseNames::default();
        for (FieldKey { name, .. }, needed) in &self.needed.objects[object].fields {
            #[cfg(test)]
            if field.request.probe.forgotten.contains(name.as_str()) {
                continue;
            }
            let by_type = syntax_by_type(field, needed);
            for (on, syntax) in &by_type {
                // The field of an interface is also that of the types that implement it, unless it has other arguments.
                let is_covered =
                    by_type.iter().any(|(other, it)| schema.is_subtype(other, on) && it.arguments == syntax.arguments);
                if is_covered {
                    continue;
                }
                *written += 1;
                if *written > MAX_TOLD_FIELDS {
                    return Err(Error::message(TOO_LARGE));
                }
                let mut syntax = syntax.clone();
                if let Some(alias) = names.alias_for(schema, on, &syntax) {
                    syntax.make_mut().alias = Some(alias);
                }
                // Another type can have a field with this name that is an object, while this one has nothing below it.
                if let Some(below) = needed.object.filter(|_| !syntax.selection_set.is_empty()) {
                    if levels == 0 {
                        return Err(Error::message(TOO_DEEP));
                    }
                    let mut selections_below = match schema.type_field(on, name) {
                        Ok(definition) => {
                            let type_below = definition.ty.inner_named_type();
                            self.selections_on(field, below, type_below, levels - 1, written)?
                        }
                        Err(_) => Vec::new(),
                    };
                    if selections_below.is_empty() {
                        selections_below.push(ast::Selection::Field(typename_syntax()));
                    }
                    syntax.make_mut().selection_set = selections_below;
                }
                selections.push(match on == type_name {
                    true => ast::Selection::Field(syntax),
                    false => in_fragment_on(on, syntax),
                });
            }
        }
        Ok(selections)
    }
}

/// How a field is written for each type that it is selected on. A field whose variables are not known is left out.
fn syntax_by_type(parameters: &ExecutionParameters, needed: &NeededField) -> IndexMap<Name, Node<ast::Field>> {
    let mut by_type = IndexMap::default();
    for occurrence in &needed.occurrences {
        let on = &occurrence.on;
        let syntax = if occurrence.is_known {
            Some(occurrence.syntax.clone())
        } else if Arc::ptr_eq(&occurrence.plan, &parameters.plan.query_plan) {
            // The variables of the plan that runs now have values already.
            let variables = &parameters.plan.coerced_variables;
            with_values(parameters, on, &occurrence.syntax, variables).map(|field| field.syntax)
        } else {
            None
        };
        if let Some(syntax) = syntax {
            by_type.entry(on.clone()).or_insert(syntax);
        }
    }
    by_type
}

/// The field in `... on Type { }`.
fn in_fragment_on(on: &Name, field: Node<ast::Field>) -> ast::Selection {
    ast::Selection::InlineFragment(Node::new(ast::InlineFragment {
        type_condition: Some(on.clone()),
        directives: Default::default(),
        selection_set: vec![ast::Selection::Field(field)],
    }))
}

/// A field that is selected on a type.
struct FieldOnType {
    on: Name,
    field: Node<ast::Field>,
}

/// The response names in the selections on one object, with the fields that have them.
///
/// The client chooses its aliases without knowing what resolvers and access checks require. If it calls the email
/// `name`, and a resolver requires the name, a resolver that is told both could only give a value for one of them.
/// The same holds for one field with two sets of arguments, one on an interface and one on a type that implements it.
#[derive(Default)]
struct ResponseNames {
    by_name: HashMap<Name, Vec<FieldOnType>>,
}
impl ResponseNames {
    /// Adds a field that is selected on this type. Gives a new alias for it if another field has its name already, or
    /// the same one with other arguments.
    fn alias_for(&mut self, schema: &Schema, on: &Name, field: &Node<ast::Field>) -> Option<Name> {
        let is_free = |others: &Vec<FieldOnType>| {
            others.iter().all(|FieldOnType { on: other_on, field: other }| {
                // An object only has the fields of its own type.
                let is_apart = other_on != on && [on, other_on].iter().all(|it| schema.get_object(it).is_some());
                (other.name == field.name && other.arguments == field.arguments) || is_apart
            })
        };
        let name = field.response_name();
        let mut alias = None;
        for number in 2.. {
            if self.by_name.get(alias.as_ref().unwrap_or(name)).is_none_or(is_free) {
                break;
            }
            alias = Some(Name::new_unchecked(&format!("{name}_{number}")));
        }
        let fields = self.by_name.entry(alias.as_ref().unwrap_or(name).clone()).or_default();
        fields.push(FieldOnType { on: on.clone(), field: field.clone() });
        alias
    }
}

/// The way from an object up to the root of the operation, or of the query of a resolver, that it is in.
struct PathToRoot<'a> {
    root: &'a ExecutionParameters,
    /// Whether the path ends at the query type, and not at the root.
    is_below_query: bool,
    /// The fields from the object up.
    path: Vec<FieldKey>,
}

/// The way from the object of the current field up to the root. `None` if a place on it has no field.
fn path_to_root(field: &ExecutionParameters) -> Option<PathToRoot<'_>> {
    let mut place = field;
    let mut path = Vec::new();
    let mut is_below_query = false;
    loop {
        let from = match &place.origin {
            ExecutionOrigin::Root => return Some(PathToRoot { root: place, is_below_query, path }),
            ExecutionOrigin::Field(object) => {
                place = object;
                continue;
            }
            ExecutionOrigin::ObjectTraversal(field) => field,
            ExecutionOrigin::ChildQueryPlan(from, target) => {
                use ChildQueryPlanTarget::*;
                if matches!(target, IsolatedRootResults { .. } | ExplicitObjectResult(_)) {
                    return Some(PathToRoot { root: place, is_below_query, path });
                }
                let is_on_query = place.is_query_type(&place.plan.query_plan.selection_set.parent_type);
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
            path.push(FieldKey::new(field.field_name(), field.alias()));
        }
        place = from;
    }
}

/// A field with values in place of its variables.
struct FieldWithValues {
    syntax: Node<ast::Field>,
    /// The coerced arguments.
    arguments: JsonMap,
}

/// The field with these variables in its arguments and directives, and its coerced arguments. `None` if an argument
/// is not valid, which is an error where the field is executed.
fn with_values(
    parameters: &ExecutionParameters,
    on: &Name,
    field: &Node<ast::Field>,
    variables: &Arc<JsonMap>,
) -> Option<FieldWithValues> {
    let schema = &parameters.request.active_schema;
    let argument_definitions = schema.schema().type_field(on, &field.name).ok()?.arguments.clone();
    let arguments = argument_values(schema.schema(), &argument_definitions, &field.arguments, variables).ok()?;
    let inliner = VariableInliner { schema: schema.clone(), variables: variables.clone(), argument_definitions };
    Some(FieldWithValues { syntax: inliner.field(field).ok()?, arguments })
}

/// Selections that were added to an object, by their addresses.
#[derive(PartialEq, Eq, Hash)]
struct SeenKey {
    object: usize,
    set: usize,
    /// 0 if the variables are not known.
    variables: usize,
}
/// What the addresses in a [`SeenKey`] belong to. As long as it is kept, nothing else can get them.
struct Seen {
    _set: Arc<SelectionSet>,
    _variables: Option<Arc<JsonMap>>,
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
    /// The selection sets that were added to an object.
    seen: HashMap<SeenKey, Seen>,
    /// For all plans without variables.
    no_variables: Arc<JsonMap>,
    /// Whether the root is that of a reference to a root field. Other references to the field share the objects, see
    /// `RequestState::query_result_of_references`. With other arguments, they can include what this one leaves out.
    is_reference: bool,
}
impl<'a> Builder<'a> {
    fn build(root: &'a ExecutionParameters) -> Outcome<NeededFields> {
        let plan = &root.plan.query_plan;
        let mut objects = vec![NeededObject::default()];
        if !root.is_query_type(&plan.selection_set.parent_type) {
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
            is_reference: matches!(
                root.origin,
                ExecutionOrigin::ChildQueryPlan(_, ChildQueryPlanTarget::ExplicitObjectResult(_))
            ),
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
            let is_on_query = self.root.is_query_type(&plan.selection_set.parent_type);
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
        coerce_variable_values(self.root.request.active_schema.schema(), &plan.variable_definitions, &values)
            .ok()
            .map(Arc::new)
    }

    /// Adds the fields of a selection set, with the fragments in it, and what each of them leads to.
    fn add_selections(&mut self, todo: Todo) -> Outcome<()> {
        let variables = todo.variables.as_deref().filter(|_| !self.is_reference);
        let context = Ctx { variables, parent_types: None };
        let address = todo.variables.as_ref().map_or(0, |variables| Arc::as_ptr(variables) as usize);
        let mut sets = vec![todo.set.clone()];
        while let Some(set) = sets.pop() {
            let key = SeenKey { object: todo.object, set: Arc::as_ptr(&set) as usize, variables: address };
            let seen = Seen { _set: set.clone(), _variables: todo.variables.clone() };
            if self.seen.insert(key, seen).is_some() {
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
                        let fragment = todo.plan.fragments.map.get(&spread.name);
                        fragments.extend(fragment.map(|fragment| fragment.selection_set.clone()));
                    }
                }
            }
            sets.extend(fragments.into_iter().rev());
        }
        Ok(())
    }

    /// Writes down that a field is read on the type `on`, and adds what it leads to: the plans that it requires, the
    /// selections below it, and the plans of the access checks for the types that it can give.
    fn add_field(&mut self, todo: &Todo, on: &Name, field: &Field) -> Outcome<()> {
        let schema = &self.root.request.active_schema;
        let Ok(definition) = schema.schema().type_field(on, &field.field.name) else { return Ok(()) };

        let mut syntax = field.field.clone();
        syntax.make_mut().directives.retain(|directive| !is_conditional_directive(directive));
        // Without variables, it does not matter that they are not known.
        let variables = match &todo.variables {
            None if !has_own_variables(&syntax) => Some(self.no_variables.clone()),
            variables => variables.clone(),
        };
        let known = variables.as_ref().and_then(|variables| with_values(self.root, on, &syntax, variables));
        let arguments_by_type = match &variables {
            Some(variables) if known.is_some() && !definition.arguments.is_empty() => {
                self.arguments_by_type(on, &syntax, variables)?
            }
            _ => Vec::new(),
        };
        let (syntax, arguments) = match known {
            Some(FieldWithValues { syntax, arguments }) => (syntax, Some(arguments)),
            None => (syntax, None),
        };
        self.add_required_plans(todo, field, &arguments_by_type, arguments.as_ref());

        if is_parent_field(definition) {
            let parent = self.needed.objects[todo.object].parent;
            if let (Some(parent), Some(set)) = (parent, &field.selection_set) {
                self.todo.push_back(Todo { object: parent, is_through_parent: true, ..todo.with_set(set) });
            }
            return Ok(());
        }

        let next = self.needed.objects.len();
        let here = &mut self.needed.objects[todo.object];
        let needed = here.fields.entry(FieldKey::new(&field.field.name, field.field.alias.as_ref())).or_default();
        needed.occurrences.push(Occurrence {
            on: on.clone(),
            syntax,
            is_known: arguments.is_some(),
            plan: todo.plan.clone(),
            variables: todo.variables.clone(),
            is_through_parent: todo.is_through_parent,
        });
        let Some(set) = &field.selection_set else { return Ok(()) };
        let object = *needed.object.get_or_insert(next);
        if object == next {
            self.needed.objects.push(NeededObject { parent: Some(todo.object), ..NeededObject::default() });
        }
        self.todo.push_back(Todo { object, ..todo.with_set(set) });
        // What a checker reads is not checked.
        if todo.plan.is_for_checker {
            return Ok(());
        }
        self.add_plans_of_type_checks(object, definition.ty.inner_named_type(), field)
    }

    /// The arguments of a field on each object type that `on` stands for. The types of an interface can have other
    /// defaults than it.
    fn arguments_by_type(
        &self,
        on: &Name,
        field: &Node<ast::Field>,
        variables: &Arc<JsonMap>,
    ) -> Outcome<Vec<ArgumentsOnType>> {
        let schema = &self.root.request.active_schema;
        let mut by_type = Vec::new();
        for object_type in schema.rels().possible_object_types(on)?.iter() {
            let Ok(own) = schema.schema().type_field(object_type, &field.name) else { continue };
            // If they are not valid for this type, the field fails where it is executed.
            if let Ok(arguments) = argument_values(schema.schema(), &own.arguments, &field.arguments, variables) {
                by_type.push(ArgumentsOnType { object_type: object_type.clone(), arguments });
            }
        }
        Ok(by_type)
    }

    /// Adds what the resolvers and access checks of a field require. They get the arguments that the field has on their
    /// type, or else `arguments`.
    fn add_required_plans(
        &mut self,
        todo: &Todo,
        field: &Field,
        arguments_by_type: &[ArgumentsOnType],
        arguments: Option<&JsonMap>,
    ) {
        for child in field.child_plans.iter() {
            let Some(plan) = self.index.get(&child.required_selection_set_id).cloned() else { continue };
            // What a checker reads is not checked.
            if todo.plan.is_for_checker && plan.is_for_checker {
                continue;
            }
            let of_type = arguments_by_type.iter().find(|it| *it.object_type == *child.origin_coordinate.type_name);
            self.add_plan(todo.object, &plan, of_type.map(|it| &it.arguments).or(arguments));
        }
    }

    /// Adds what the access checks of all object types require that a field of type `field_type` can give.
    fn add_plans_of_type_checks(&mut self, object: usize, field_type: &Name, field: &Field) -> Outcome<()> {
        for object_type in self.root.request.active_schema.rels().possible_object_types(field_type)?.iter() {
            for plan in field.plans_for_type_checkers(object_type)? {
                if plan.required_selection_set_id.is_none_or(|id| self.added.insert(id)) {
                    self.index.add(&plan.index());
                }
                self.add_plan(object, &plan, None);
            }
        }
        Ok(())
    }
}

/// Whether the field has variables in its arguments or directives. Those of the fields below it do not count.
fn has_own_variables(field: &Node<ast::Field>) -> bool {
    let mut own = field.clone();
    own.make_mut().selection_set.clear();
    !collect_variable_references(AstNode::Field(&own)).is_empty()
}
