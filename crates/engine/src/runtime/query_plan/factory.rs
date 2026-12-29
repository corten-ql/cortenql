//! Builds query plans from syntax.
//!
//! [`QueryPlanFactory`] is what the rest of the engine calls. [`DefaultQueryPlanFactory`] builds a
//! new plan for every call, and `CachedQueryPlanFactory` in `cached` keeps plans. Both use the
//! functions of this module.
//!
//! `QueryPlanBuilder` walks the selections of one document, subquery or required selection set
//! and produces the `QueryPlan`. For each field it asks the `RequiredSelectionSetRegistry` what
//! the resolver and the checkers of the field require, and builds a plan for each of those
//! required selection sets in the same way. Those plans go into the index of the plan that needs
//! them. `RequiredPlans` keeps them, so that each is built once for a document, or once for an
//! engine with the cached factory, and it stops required selection sets that depend on
//! themselves from being built forever.
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use apollo_compiler::ast::{self, Definition, Document, OperationType};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::masked_set::MaskedSet;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::variable_usages::collect_variable_definitions;

use super::{
    Field, FieldChildPlan, FragmentDefinition, FragmentSpread, Fragments, InlineFragment, QueryPlan, QueryPlanIndex,
    Selection, SelectionSet, SelectionVariableReference, VariableUse,
};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSetId};
use crate::api::variables_resolver::VariablesResolver;
use crate::runtime::constraints::{conditional_directive_variable_name, is_conditional_directive, Constraints, Ctx};
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::resolvers::dispatcher::{DispatcherRegistry, RequiredSelectionSetRegistry};

/// What plans are built for. Cheap to clone.
#[derive(Clone)]
pub struct Parameters {
    /// The text of the document. Only used to find a cached plan.
    pub query: Arc<str>,
    /// The schema that the selections are on. It decides which types and fields exist and which
    /// object types an abstract type has.
    pub schema: EngineSchema,
    /// What the client sees of the schema. In a document, it decides which objects a fragment applies to: an object can
    /// implement an interface without the client seeing that. By default it is `schema`.
    pub client_schema: EngineSchema,
    /// Tells what the resolver and the checkers of a field or type require.
    pub registry: Arc<dyn RequiredSelectionSetRegistry>,
    /// Tells which fields have a resolver, for `Field::resolved_by_coordinate`. Empty by default.
    pub dispatcher_registry: Arc<DispatcherRegistry>,
}
impl Parameters {
    /// Parameters with no dispatchers, for a client that sees the whole schema.
    pub fn new(query: &str, schema: EngineSchema, registry: Arc<dyn RequiredSelectionSetRegistry>) -> Self {
        let client_schema = schema.clone();
        Self { query: query.into(), schema, client_schema, registry, dispatcher_registry: Arc::default() }
    }
}

/// The definition in a document to build a plan for. Without a name it is the first operation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DocumentKey {
    /// The operation of this name, or the first operation for `None`.
    Operation(Option<String>),
    /// The fragment of this name. The plan is on its type condition.
    Fragment(String),
}
impl DocumentKey {
    /// The first operation, or the first fragment if there is none. Fails if the document has
    /// neither.
    pub(super) fn first_of(document: &Document) -> Result<Self, Error> {
        let mut operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
        if let Some(operation) = operations.next() {
            return Ok(Self::Operation(operation.name.as_ref().map(Name::to_string)));
        }
        match document.definitions.iter().find_map(Definition::as_fragment_definition) {
            Some(fragment) => Ok(Self::Fragment(fragment.name.to_string())),
            None => Err(internal_error("document contains no fragment or operation definitions")),
        }
    }
}

/// A factory belongs to one engine. Other engines have other required selection sets.
///
/// Building a plan does not wait for anything, so unlike upstream this is not asynchronous.
pub trait QueryPlanFactory: Send + Sync {
    /// The plan for one definition of the document, by default the first operation, or the first
    /// fragment if there is none.
    /// The text in the parameters must be that of the document, since it identifies a cached plan.
    ///
    /// Fails if the definition is not in the document, if the schema has no root type for the
    /// operation, or if a type, field or fragment in the selections does not exist.
    fn build(
        &self,
        parameters: &Parameters,
        document: &Document,
        document_key: Option<DocumentKey>,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error>;

    /// The plan for selections on a type, with the fragments they spread, as for a subquery of a
    /// resolver. The plan gets this attribution, not that of the parameters.
    ///
    /// Fails if the type is not an object, interface or union type of the schema.
    fn build_from_parsed_selections(
        &self,
        parameters: &Parameters,
        selections: &ParsedSelections,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error>;

    /// The plan for the selections that a resolver was given or made, with `fragments` for the
    /// spreads in them. If `@skip` or `@include` leaves out everything, the plan gives an empty object.
    fn build_from_selections(
        &self,
        parameters: &Parameters,
        selections: &dyn EngineSelectionSet,
        attribution: Option<ExecutionAttribution>,
        fragments: &FragmentDefinitions,
    ) -> Result<Arc<QueryPlan>, Error> {
        let parsed = ParsedSelections {
            type_name: selections.type_name().to_owned(),
            selections: selections.to_executable_selection_set()?,
            fragments: fragments.clone(),
        };
        self.build_from_parsed_selections(parameters, &parsed, attribution)
    }
}

/// Builds a new plan every time.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultQueryPlanFactory;
impl QueryPlanFactory for DefaultQueryPlanFactory {
    fn build(
        &self,
        parameters: &Parameters,
        document: &Document,
        document_key: Option<DocumentKey>,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error> {
        let key = document_key.map_or_else(|| DocumentKey::first_of(document), Ok)?;
        build_document_plan(parameters, document, &key, attribution, &Arc::default())
    }
    fn build_from_parsed_selections(
        &self,
        parameters: &Parameters,
        selections: &ParsedSelections,
        attribution: Option<ExecutionAttribution>,
    ) -> Result<Arc<QueryPlan>, Error> {
        build_selections_plan(parameters, selections, attribution, &Arc::default())
    }
}

/// Builds the plan for the definition of `document` that `key` names.
///
/// For an operation the plan is on the root type of its kind, for a fragment on its type
/// condition. Required plans are looked up in and added to `required_plans`.
pub(crate) fn build_document_plan(
    parameters: &Parameters,
    document: &Document,
    key: &DocumentKey,
    attribution: Option<ExecutionAttribution>,
    required_plans: &Arc<RequiredPlans>,
) -> Result<Arc<QueryPlan>, Error> {
    let fragments = FragmentDefinitions::of_document(document);
    let schema = &parameters.schema;
    let (selections, parent_type) = match key {
        DocumentKey::Operation(name) => {
            let operation = operation_named(document, name.as_deref())?;
            (operation.selection_set.clone(), root_type_name(schema, operation.operation_type)?)
        }
        DocumentKey::Fragment(name) => {
            let Some(fragment) = fragments.get(name) else {
                return Err(internal_error(format!("Fragment `{name}` not found in document")));
            };
            (fragment.selection_set.clone(), composite_type(schema, &fragment.type_condition)?)
        }
    };
    let (fragments, mut building) = (Arc::new(fragments), Vec::new());
    let mut builder = QueryPlanBuilder::new(parameters, &fragments, &[], required_plans, &mut building);
    builder.fragment_schema = &parameters.client_schema;
    builder.build(&selections, parent_type, attribution, None)
}

/// The operation with this name, or the first one of the document without a name.
fn operation_named<'a>(
    document: &'a Document,
    name: Option<&str>,
) -> Result<&'a Node<ast::OperationDefinition>, Error> {
    let mut operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
    let found = operations.find(|operation| name.is_none() || operation.name.as_deref() == name);
    found.ok_or_else(|| internal_error(format!("Operation `{}` not found in document", name.unwrap_or("null"))))
}

/// The name of the type that operations of this kind start on. Fails if the schema has none.
fn root_type_name(schema: &EngineSchema, operation_type: OperationType) -> Result<Name, Error> {
    let roots = &schema.schema().schema_definition;
    let (kind, root) = match operation_type {
        OperationType::Query => ("query", &roots.query),
        OperationType::Mutation => ("mutation", &roots.mutation),
        OperationType::Subscription => ("subscription", &roots.subscription),
    };
    let root = root.as_ref().ok_or_else(|| internal_error(format!("The schema has no {kind} type")))?;
    Ok(root.name.clone())
}

/// Builds the plan for selections on a type that are not part of a document.
pub(super) fn build_selections_plan(
    parameters: &Parameters,
    selections: &ParsedSelections,
    attribution: Option<ExecutionAttribution>,
    required_plans: &Arc<RequiredPlans>,
) -> Result<Arc<QueryPlan>, Error> {
    let parent_type = composite_type(&parameters.schema, &selections.type_name)?;
    let fragments = Arc::new(selections.fragments.clone());
    QueryPlanBuilder::new(parameters, &fragments, &[], required_plans, &mut Vec::new()).build(
        &selections.selections,
        parent_type,
        attribution,
        None,
    )
}

/// The name of this object, interface or union type.
fn composite_type(schema: &EngineSchema, name: &str) -> Result<Name, Error> {
    find_composite_type(schema, name).ok_or_else(|| internal_error(format!("Type {name} not found in schema.")))
}
/// `None` if there is no object, interface or union type with this name.
fn find_composite_type(schema: &EngineSchema, name: &str) -> Option<Name> {
    match schema.schema().types.get_key_value(name)? {
        (name, ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_)) => Some(name.clone()),
        _ => None,
    }
}

/// The plans that were built for required selection sets.
///
/// The plans for one document or engine are in an outer set. While a plan of that set is built, the
/// plans below it go into an inner set of its own. They may be incomplete, because a required
/// selection set that depends on itself is not built again, so no other plan may use them.
#[derive(Default)]
pub(crate) struct RequiredPlans(Mutex<HashMap<RequiredPlanKey, RequiredPlan>>);

/// A required selection set on one schema. An engine can plan the same set on several schemas.
#[derive(PartialEq, Eq)]
struct RequiredPlanKey {
    id: RequiredSelectionSetId,
    schema: EngineSchema,
}
impl Hash for RequiredPlanKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

/// An entry of `RequiredPlans`.
struct RequiredPlan {
    plan: Arc<QueryPlan>,
    /// Keeps the inner set alive. The plan itself only has a weak reference to it, because the inner
    /// set also contains the plan.
    _inner: Option<Arc<RequiredPlans>>,
}

impl RequiredPlans {
    /// The plan that was built for this required selection set, if any.
    fn get(&self, key: &RequiredPlanKey) -> Option<Arc<QueryPlan>> {
        let plans = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        plans.get(key).map(|found| found.plan.clone())
    }
    /// Adds `new` unless there is a plan for the key already. Gives the plan that is in the set
    /// afterwards.
    fn get_or_insert(&self, key: RequiredPlanKey, new: RequiredPlan) -> Arc<QueryPlan> {
        let mut plans = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        plans.entry(key).or_insert(new).plan.clone()
    }
}

/// Like [`build_required_plan`] when nothing else is being built, so it always gives a plan. It has the variable
/// resolvers and the attribution of the required selections.
pub(crate) fn build_top_level_required_plan(
    parameters: &Parameters,
    plans: &Arc<RequiredPlans>,
    required: &RequiredSelectionSet,
) -> Result<Arc<QueryPlan>, Error> {
    let plan = build_required_plan(parameters, plans, &mut Vec::new(), required)?;
    plan.ok_or_else(|| internal_error("RequiredSelectionSet plan build was skipped due to a cycle"))
}

/// The plan from `plans`, or a new one. Gives `None` if this one is being built right now.
///
/// `building` has the required selection sets that are being built, outermost first. If it is
/// empty this is an outer plan: what it needs is built into a new inner set, and the finished plan
/// goes into `plans` together with that set. Otherwise `plans` is the inner set of the outer plan
/// and the new plan only goes there.
///
/// Two threads may build the same plan at the same time. They do not wait for each other, because
/// they could end up waiting forever if the required selection sets depend on each other.
fn build_required_plan(
    parameters: &Parameters,
    plans: &Arc<RequiredPlans>,
    building: &mut Vec<RequiredSelectionSetId>,
    required: &RequiredSelectionSet,
) -> Result<Option<Arc<QueryPlan>>, Error> {
    let id = required.id();
    let key = || RequiredPlanKey { id, schema: parameters.schema.clone() };
    if let Some(plan) = plans.get(&key()) {
        return Ok(Some(plan));
    }
    if building.contains(&id) {
        return Ok(None);
    }
    let is_outer = building.is_empty();
    let inner = if is_outer { Arc::default() } else { plans.clone() };
    let selections = required.selections();
    let parent_type = composite_type(&parameters.schema, &selections.type_name)?;
    let fragments = Arc::new(selections.fragments.clone());
    building.push(id);
    let plan = QueryPlanBuilder::new(parameters, &fragments, required.variables_resolvers(), &inner, building).build(
        &selections.selections,
        parent_type,
        required.attribution().cloned(),
        Some(required),
    );
    building.pop();
    // A type checker can select a field of the type it checks. Then its plan is looked up in here.
    let plan = inner.get_or_insert(key(), RequiredPlan { plan: plan?, _inner: None });
    Ok(Some(match is_outer {
        true => plans.get_or_insert(key(), RequiredPlan { plan, _inner: Some(inner) }),
        false => plan,
    }))
}

/// Builds the plans for the type checkers of a field's value when they are needed.
///
/// They are not built with the plan of the field, because an interface can have many
/// implementations, while execution only needs the one that a field resolved to.
pub struct TypeCheckerPlans {
    parameters: Parameters,
    /// The set to look the plans up in and to add them to.
    plans: PlansHandle,
}
/// How `TypeCheckerPlans` refers to the set of plans it uses.
enum PlansHandle {
    /// For the plan of a document, which is not in the set itself.
    Owned(Arc<RequiredPlans>),
    /// For a plan that is in the set. If nothing keeps the set anymore, the plans are built again.
    InSet(Weak<RequiredPlans>),
}
impl TypeCheckerPlans {
    /// The plans of what the type checkers of `object_type` require. Empty if it has none.
    ///
    /// Fails if a plan cannot be built.
    pub(super) fn plans_for(&self, object_type: &str) -> Result<Vec<Arc<QueryPlan>>, Error> {
        let required = self.parameters.registry.for_type_checker(object_type);
        if required.is_empty() {
            return Ok(Vec::new());
        }
        let plans = match &self.plans {
            PlansHandle::Owned(plans) => plans.clone(),
            PlansHandle::InSet(plans) => plans.upgrade().unwrap_or_default(),
        };
        required.iter().map(|required| build_top_level_required_plan(&self.parameters, &plans, required)).collect()
    }
}

/// What applies to all selections of a set.
#[derive(Clone)]
struct Scope {
    parent_type: Name,
    /// The conditions of the fragments around the set. They do not go beyond the enclosing field.
    constraints: Constraints,
    /// The variables in `@skip` and `@include` of the selection that the set belongs to.
    enclosing_variable_references: Vec<SelectionVariableReference>,
    /// The nearest field above with a resolver, as in `Field::resolved_by_coordinate`.
    resolved_by_coordinate: Option<Coordinate>,
}

/// The plans that a whole plan or fragment definition needs.
#[derive(Default)]
struct Dependencies {
    /// Those for variables. They run first.
    child_plan_ids: IndexSet<RequiredSelectionSetId>,
    /// All of them, for variables, resolvers and checkers, with the plans that those need.
    index: QueryPlanIndex,
}

/// Builds one plan. The plans that it needs are built by other builders, see `build_required_plan`.
struct QueryPlanBuilder<'a> {
    parameters: &'a Parameters,
    /// The schema that decides which objects a fragment applies to: that of the client for a document, and the full one
    /// for what resolvers and checkers select.
    fragment_schema: &'a EngineSchema,
    /// The fragment definitions that spreads refer to, as written.
    fragments: &'a Arc<FragmentDefinitions>,
    /// The resolvers for the variables of the required selection set that is planned. Empty for a
    /// document or subquery, whose variables come from the request.
    variables_resolvers: &'a [Arc<dyn VariablesResolver>],
    /// The same resolvers by the names of the variables that they produce.
    resolver_by_variable: HashMap<String, &'a Arc<dyn VariablesResolver>>,
    /// Where the plans of required selection sets are looked up and kept.
    required_plans: &'a Arc<RequiredPlans>,
    /// The required selection sets that this plan is a part of.
    building: &'a mut Vec<RequiredSelectionSetId>,
    /// Shared by all fields of the plan whose value can be an object.
    type_checker_plans: Arc<TypeCheckerPlans>,
    /// The child plans of the fields so far with all plans that they need, by the parent type and name of the field. A
    /// query can select a field many times, and there is a child plan for each type that implements an interface.
    child_plans: HashMap<(Name, Name), (Arc<[FieldChildPlan]>, QueryPlanIndex)>,
    /// The fragments that were planned so far, by name.
    planned_fragments: IndexMap<Name, Arc<FragmentDefinition>>,
    /// The fragments that the current selection is in.
    active_fragments: Vec<Name>,
}

impl<'a> QueryPlanBuilder<'a> {
    /// A builder for a plan whose selections spread `fragments`. `building` is empty unless the plan
    /// is needed by a required selection set that is being built.
    fn new(
        parameters: &'a Parameters,
        fragments: &'a Arc<FragmentDefinitions>,
        variables_resolvers: &'a [Arc<dyn VariablesResolver>],
        required_plans: &'a Arc<RequiredPlans>,
        building: &'a mut Vec<RequiredSelectionSetId>,
    ) -> Self {
        let by_variable = |resolver: &'a Arc<dyn VariablesResolver>| {
            resolver.variable_names().into_iter().map(move |name| (name, resolver))
        };
        let plans = match building.is_empty() {
            true => PlansHandle::Owned(required_plans.clone()),
            false => PlansHandle::InSet(Arc::downgrade(required_plans)),
        };
        Self {
            parameters,
            fragment_schema: &parameters.schema,
            fragments,
            variables_resolvers,
            resolver_by_variable: variables_resolvers.iter().flat_map(by_variable).collect(),
            required_plans,
            building,
            type_checker_plans: Arc::new(TypeCheckerPlans { parameters: parameters.clone(), plans }),
            child_plans: HashMap::new(),
            planned_fragments: IndexMap::default(),
            active_fragments: Vec::new(),
        }
    }

    /// Plans `selections` on `parent_type` and puts the plan together.
    ///
    /// The plan only keeps the variable definitions and variable resolvers for variables that a kept
    /// selection can use.
    fn build(
        mut self,
        selections: &[ast::Selection],
        parent_type: Name,
        attribution: Option<ExecutionAttribution>,
        required: Option<&RequiredSelectionSet>,
    ) -> Result<Arc<QueryPlan>, Error> {
        let mut dependencies = Dependencies::default();
        let scope = self.root_scope(parent_type)?;
        let selection_set = self.selection_set(selections, &scope, &mut dependencies)?;
        let fragments = Fragments { map: Arc::new(self.planned_fragments), source: self.fragments.clone() };
        let active_variables = active_variable_names(&selection_set, &fragments);
        let mut variable_definitions = collect_variable_definitions(
            AstNode::SelectionSet(selections),
            self.parameters.schema.schema(),
            &scope.parent_type,
            self.fragments,
        )?;
        variable_definitions.retain(|definition| active_variables.contains(definition.name.as_str()));
        let is_active = |resolver: &&Arc<dyn VariablesResolver>| {
            resolver.variable_names().iter().any(|name| active_variables.contains(name.as_str()))
        };
        let variables_resolvers = self.variables_resolvers.iter().filter(is_active).cloned().collect();
        Ok(Arc::new(QueryPlan {
            selection_set: Arc::new(selection_set),
            fragments,
            variables_resolvers,
            child_plan_ids: dependencies.child_plan_ids.into_iter().collect(),
            base_index: dependencies.index,
            attribution,
            variable_definitions,
            required_selection_set_id: required.map(RequiredSelectionSet::id),
            is_for_checker: required.is_some_and(RequiredSelectionSet::for_checker),
            contains_defer: OnceLock::new(),
            has_fixed_fields: OnceLock::new(),
            root_fields: Arc::default(),
        }))
    }

    /// The scope of the selections directly in a plan or fragment definition on this type.
    fn root_scope(&self, parent_type: Name) -> Result<Scope, Error> {
        Ok(Scope {
            constraints: Constraints::Unconstrained.narrow_to_impls(&parent_type, &self.parameters.schema)?,
            parent_type,
            enclosing_variable_references: Vec::new(),
            resolved_by_coordinate: None,
        })
    }

    /// Plans the selections of one set in order. What they need is added to `dependencies`.
    fn selection_set(
        &mut self,
        selections: &[ast::Selection],
        scope: &Scope,
        dependencies: &mut Dependencies,
    ) -> Result<SelectionSet, Error> {
        let mut result = SelectionSet::new(scope.parent_type.clone(), Vec::with_capacity(selections.len()));
        result.enclosing_variable_references.clone_from(&scope.enclosing_variable_references);
        for selection in selections {
            match selection {
                ast::Selection::Field(field) => self.field(field, scope, &mut result, dependencies)?,
                ast::Selection::InlineFragment(fragment) => {
                    self.inline_fragment(fragment, scope, &mut result, dependencies)?
                }
                ast::Selection::FragmentSpread(spread) => {
                    self.fragment_spread(spread, scope, &mut result, dependencies)?
                }
            }
        }
        Ok(result)
    }

    /// The plans for what the resolvers and checkers of a field require, with all plans that they need. There can be
    /// some for each of the object types that `parent_type` stands for. They are planned once for each field.
    fn child_plans_of(
        &mut self,
        parent_type: &Name,
        parent_types: &MaskedSet<Name>,
        field_name: &Name,
    ) -> Result<(Arc<[FieldChildPlan]>, QueryPlanIndex), Error> {
        let key = (parent_type.clone(), field_name.clone());
        if let Some(known) = self.child_plans.get(&key) {
            return Ok(known.clone());
        }
        let mut child_plans = Vec::new();
        let mut needed = Dependencies::default();
        for object_type in parent_types.iter() {
            for required in self.parameters.registry.for_field(object_type, field_name) {
                child_plans.push(FieldChildPlan {
                    required_selection_set_id: required.id(),
                    parent_type: self.plan_required(&required, &mut needed)?,
                    origin_coordinate: Coordinate::new(object_type.as_str(), field_name.as_str()),
                });
            }
        }
        let planned = (Arc::from(child_plans), needed.index);
        self.child_plans.insert(key, planned.clone());
        Ok(planned)
    }

    /// Plans a field with what is below it and adds it to `result`.
    ///
    /// A field that can never be collected is left out. If that is because of `@skip` or `@include`,
    /// its result key is recorded as conditionally excluded. Otherwise the plans for what its
    /// resolver and checkers require are built, for every object type that the parent type can have.
    /// Fails if the field is not in the schema.
    fn field(
        &mut self,
        field: &Node<ast::Field>,
        scope: &Scope,
        result: &mut SelectionSet,
        dependencies: &mut Dependencies,
    ) -> Result<(), Error> {
        let parameters = self.parameters;
        let schema = &parameters.schema;
        let parent_type = &scope.parent_type;
        let Ok(definition) = schema.schema().type_field(parent_type, &field.name) else {
            return Err(internal_error(format!("Field {parent_type}.{} not found in schema.", field.name)));
        };
        let field_type = definition.ty.inner_named_type();
        let possible_parent_types = schema.rels().possible_object_types(parent_type)?;

        let by_directives = scope.constraints.with_directives(&field.directives)?;
        let constraints = by_directives.narrow_types(possible_parent_types);
        if is_drop(&constraints) {
            // A field that is only dropped because of its type may just be in a fragment that can
            // never apply, so its key is not reported as missing.
            if is_drop(&by_directives) {
                let coordinate = Coordinate::new(parent_type.as_str(), field.response_name().as_str());
                result.conditionally_excluded_coordinates.insert(coordinate);
            }
            return Ok(());
        }

        let variable_references = variable_references(&field.arguments, &field.directives)?;
        self.plan_variables(&variable_references, dependencies)?;
        let (child_plans, needed) = self.child_plans_of(parent_type, possible_parent_types, &field.name)?;
        dependencies.index.add(&needed);
        let has_resolver = parameters.dispatcher_registry.field_resolver(parent_type, &field.name).is_some();
        let resolved_by_coordinate = match has_resolver {
            true => Some(Coordinate::new(parent_type.as_str(), field.name.as_str())),
            false => scope.resolved_by_coordinate.clone(),
        };
        let mut selection_set = None;
        if !field.selection_set.is_empty() {
            let possible_types = schema.rels().possible_object_types(field_type)?.clone();
            let below = Scope {
                parent_type: field_type.clone(),
                constraints: Constraints::new(&field.directives, Some(possible_types))?,
                enclosing_variable_references: conditional(&variable_references).collect(),
                resolved_by_coordinate: resolved_by_coordinate.clone(),
            };
            selection_set = Some(Arc::new(self.selection_set(&field.selection_set, &below, dependencies)?));
        }
        let can_be_object = find_composite_type(schema, field_type).is_some();
        result.selections.push(Selection::Field(Arc::new(Field {
            result_key: field.response_name().clone(),
            constraints,
            field: field.clone(),
            selection_set,
            child_plans,
            type_checker_plans: can_be_object.then(|| self.type_checker_plans.clone()),
            resolved_by_coordinate,
            variable_references,
        })));
        Ok(())
    }

    /// Plans an inline fragment and adds it to `result`, unless its conditions or its type condition
    /// mean that it can never apply. In the first case the result keys in it are recorded as
    /// conditionally excluded.
    fn inline_fragment(
        &mut self,
        fragment: &Node<ast::InlineFragment>,
        scope: &Scope,
        result: &mut SelectionSet,
        dependencies: &mut Dependencies,
    ) -> Result<(), Error> {
        let schema = &self.parameters.schema;
        let type_condition = composite_type(schema, fragment.type_condition.as_ref().unwrap_or(&scope.parent_type))?;
        let by_directives = scope.constraints.with_directives(&fragment.directives)?;
        if is_drop(&by_directives) {
            return self.exclude(&fragment.selection_set, &type_condition, result);
        }
        let constraints = by_directives.narrow_to_impls(&type_condition, self.fragment_schema)?;
        if is_drop(&constraints) {
            return Ok(());
        }
        let variable_references = variable_references(&[], &fragment.directives)?;
        self.plan_variables(&variable_references, dependencies)?;
        let mut below = scope.clone();
        below.parent_type = type_condition;
        below.constraints = constraints.clone();
        below.enclosing_variable_references.extend(conditional(&variable_references));
        let selection_set = self.selection_set(&fragment.selection_set, &below, dependencies)?;
        result.selections.push(Selection::InlineFragment(InlineFragment {
            selection_set: Arc::new(selection_set),
            constraints,
            variable_references,
            inline_fragment: Some(fragment.clone()),
        }));
        Ok(())
    }

    /// Plans a fragment spread like an inline fragment, and its definition if that was not done yet.
    /// The dependencies of the definition become those of what spreads it.
    ///
    /// A spread of a fragment that is being planned is left out. Fails if the fragment is not defined.
    fn fragment_spread(
        &mut self,
        spread: &Node<ast::FragmentSpread>,
        scope: &Scope,
        result: &mut SelectionSet,
        dependencies: &mut Dependencies,
    ) -> Result<(), Error> {
        let name = &spread.fragment_name;
        let definition = find_fragment(self.fragments, name)?;
        let type_condition = composite_type(&self.parameters.schema, &definition.type_condition)?;
        // Valid documents have no cycles. Upstream does not stop at all of them.
        if self.active_fragments.contains(name) {
            return Ok(());
        }
        let by_directives = scope.constraints.with_directives(&spread.directives)?;
        if is_drop(&by_directives) {
            return self.exclude(&definition.selection_set, &type_condition, result);
        }
        let constraints = by_directives.narrow_to_impls(&type_condition, self.fragment_schema)?;
        if is_drop(&constraints) {
            return Ok(());
        }
        let variable_references = variable_references(&[], &spread.directives)?;
        self.plan_variables(&variable_references, dependencies)?;
        let planned = self.fragment_definition(definition, type_condition)?;
        dependencies.child_plan_ids.extend(&planned.child_plan_ids);
        dependencies.index.add(&planned.index);
        result.selections.push(Selection::FragmentSpread(FragmentSpread {
            name: name.clone(),
            constraints,
            variable_references,
            fragment_spread: Some(spread.clone()),
        }));
        Ok(())
    }

    /// Each fragment is planned once, however often it is spread.
    fn fragment_definition(
        &mut self,
        definition: &Node<ast::FragmentDefinition>,
        type_condition: Name,
    ) -> Result<Arc<FragmentDefinition>, Error> {
        if let Some(planned) = self.planned_fragments.get(&definition.name) {
            return Ok(planned.clone());
        }
        let mut dependencies = Dependencies::default();
        let variable_references = variable_references(&[], &definition.directives)?;
        self.plan_variables(&variable_references, &mut dependencies)?;
        let scope = self.root_scope(type_condition)?;
        self.active_fragments.push(definition.name.clone());
        let selection_set = self.selection_set(&definition.selection_set, &scope, &mut dependencies);
        self.active_fragments.pop();
        let planned = Arc::new(FragmentDefinition {
            selection_set: Arc::new(selection_set?),
            definition: definition.clone(),
            child_plan_ids: dependencies.child_plan_ids.into_iter().collect(),
            variable_references,
            index: dependencies.index,
        });
        self.planned_fragments.insert(definition.name.clone(), planned.clone());
        Ok(planned)
    }

    /// Plans what the resolvers of these variables require. The variables below a selection are not
    /// included, because they are planned with the selections that use them.
    fn plan_variables(
        &mut self,
        references: &[SelectionVariableReference],
        dependencies: &mut Dependencies,
    ) -> Result<(), Error> {
        let names: IndexSet<&str> = references.iter().map(|reference| reference.name.as_str()).collect();
        for name in names {
            let resolver = self.resolver_by_variable.get(name).copied();
            if let Some(required) = resolver.and_then(|resolver| resolver.required_selection_set()) {
                self.plan_required(required, dependencies)?;
                dependencies.child_plan_ids.insert(required.id());
            }
        }
        Ok(())
    }

    /// Adds the plan to the index, unless it is being built right now. Returns the type it is on.
    fn plan_required(
        &mut self,
        required: &RequiredSelectionSet,
        dependencies: &mut Dependencies,
    ) -> Result<Name, Error> {
        let parent_type = composite_type(&self.parameters.schema, &required.selections().type_name)?;
        if let Some(plan) = build_required_plan(self.parameters, self.required_plans, self.building, required)? {
            dependencies.index.add(&plan.index());
        }
        Ok(parent_type)
    }

    /// Records all result keys in these selections as missing.
    fn exclude(
        &self,
        selections: &[ast::Selection],
        parent_type: &Name,
        result: &mut SelectionSet,
    ) -> Result<(), Error> {
        // Going through each fragment once is enough, since it always adds the same keys.
        let mut visited: HashSet<&Name> = self.active_fragments.iter().collect();
        let mut to_visit = vec![(selections, parent_type.clone())];
        while let Some((selections, parent_type)) = to_visit.pop() {
            for selection in selections {
                match selection {
                    ast::Selection::Field(field) => {
                        let coordinate = Coordinate::new(parent_type.as_str(), field.response_name().as_str());
                        result.conditionally_excluded_coordinates.insert(coordinate);
                    }
                    ast::Selection::InlineFragment(fragment) => {
                        let type_condition = fragment.type_condition.as_ref().unwrap_or(&parent_type);
                        let type_condition = composite_type(&self.parameters.schema, type_condition)?;
                        to_visit.push((&fragment.selection_set, type_condition));
                    }
                    ast::Selection::FragmentSpread(spread) => {
                        if visited.insert(&spread.fragment_name) {
                            let definition = find_fragment(self.fragments, &spread.fragment_name)?;
                            let type_condition = composite_type(&self.parameters.schema, &definition.type_condition)?;
                            to_visit.push((&definition.selection_set, type_condition));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// The definition of this fragment. Fails if there is none.
fn find_fragment<'a>(
    fragments: &'a FragmentDefinitions,
    name: &str,
) -> Result<&'a Node<ast::FragmentDefinition>, Error> {
    fragments.get(name).ok_or_else(|| internal_error(format!("Missing fragment definition: {name}")))
}

/// Whether the constraints rule the selection out for all variables and types.
fn is_drop(constraints: &Constraints) -> bool {
    constraints.solve(Ctx::default()).is_drop()
}

/// Those references that are in `@skip` or `@include`.
fn conditional(references: &[SelectionVariableReference]) -> impl Iterator<Item = SelectionVariableReference> + '_ {
    references.iter().filter(|reference| reference.kind == VariableUse::ConditionalDirective).cloned()
}

/// The variables in these arguments and directives, each once for every kind of use, in order.
/// Fails if `@skip` or `@include` has no valid `if` argument.
fn variable_references(
    arguments: &[Node<ast::Argument>],
    directives: &[Node<ast::Directive>],
) -> Result<Vec<SelectionVariableReference>, Error> {
    let mut references = IndexSet::default();
    let mut add = |names: IndexSet<Name>, kind| {
        references.extend(names.into_iter().map(|name| SelectionVariableReference { name, kind }));
    };
    for argument in arguments {
        add(collect_variable_references(argument), VariableUse::FieldArgument);
    }
    for directive in directives {
        if is_conditional_directive(directive) {
            let name = conditional_directive_variable_name(directive)?;
            add(name.into_iter().collect(), VariableUse::ConditionalDirective);
        } else {
            add(collect_variable_references(directive), VariableUse::Directive);
        }
    }
    Ok(references.into_iter().collect())
}

/// The variables that can be needed when these selections are executed: those of all selections
/// that are not ruled out, at any depth and in the fragments they spread.
fn active_variable_names<'a>(selection_set: &'a SelectionSet, fragments: &'a Fragments) -> HashSet<&'a str> {
    let mut names = HashSet::new();
    let mut add = |references: &'a [SelectionVariableReference]| {
        names.extend(references.iter().map(|reference| reference.name.as_str()));
    };
    let mut visited = HashSet::new();
    let mut to_visit = vec![selection_set];
    while let Some(set) = to_visit.pop() {
        add(&set.enclosing_variable_references);
        for selection in set.selections.iter().filter(|selection| !is_drop(selection.constraints())) {
            add(selection.variable_references());
            match selection {
                Selection::Field(field) => to_visit.extend(field.selection_set.as_deref()),
                Selection::InlineFragment(fragment) => to_visit.push(&fragment.selection_set),
                Selection::FragmentSpread(spread) => {
                    let is_new = visited.insert(&spread.name);
                    if let Some(definition) = fragments.get(&spread.name).filter(|_| is_new) {
                        add(&definition.variable_references);
                        to_visit.push(&definition.selection_set);
                    }
                }
            }
        }
    }
    names
}
