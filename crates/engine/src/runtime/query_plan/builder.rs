//! Builds query plans from syntax.
//!
//! The rest of the engine calls `QueryPlanCache` in `cache`, which keeps plans. It builds
//! them with the functions of this module.
//!
//! `QueryPlanBuilder` walks the selections of one document, subquery or required selection set
//! and produces the `QueryPlan`. For each field it asks the `RequiredSelectionSetRegistry` what
//! the resolver and the checkers of the field require, and notes that in the plan. `RequiredPlans`
//! builds the plans for that in the same way, once for an engine, when they are executed.
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::ast::{self, Document, OperationDefinition, OperationType};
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
    are_fixed, Field, FieldChildPlan, FragmentDefinition, FragmentSpread, Fragments, InlineFragment, QueryPlan,
    Selection, SelectionSet, SelectionVariableReference, VariableUse,
};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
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

/// Builds the plan for an operation of `document`, on the root type of its kind.
///
/// Required plans are looked up in and added to `required_plans`.
pub(crate) fn build_operation_plan(
    parameters: &Parameters,
    document: &Document,
    operation: &OperationDefinition,
    attribution: Option<ExecutionAttribution>,
) -> Result<Arc<QueryPlan>, Error> {
    let fragments = Arc::new(FragmentDefinitions::of_document(document));
    let parent_type = root_type_name(&parameters.schema, operation.operation_type)?;
    let mut builder = QueryPlanBuilder::new(parameters, &fragments, &[]);
    builder.fragment_schema = &parameters.client_schema;
    builder.build(&operation.selection_set, parent_type, attribution, None)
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
) -> Result<Arc<QueryPlan>, Error> {
    let parent_type = composite_type(&parameters.schema, &selections.type_name)?;
    let fragments = Arc::new(selections.fragments.clone());
    QueryPlanBuilder::new(parameters, &fragments, &[]).build(&selections.selections, parent_type, attribution, None)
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

/// The plans for what resolvers, access checks and variables require. Each is built once for an engine.
#[derive(Default)]
pub struct RequiredPlans {
    plans: Mutex<HashMap<RequiredPlanKey, Arc<QueryPlan>>>,
}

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

impl RequiredPlans {
    /// The plan for these selections. Two requests may build the same one at the same time, and then the first is kept.
    pub fn get_or_build(
        &self,
        parameters: &Parameters,
        required: &RequiredSelectionSet,
    ) -> Result<Arc<QueryPlan>, Error> {
        let key = RequiredPlanKey { id: required.id, schema: parameters.schema.clone() };
        if let Some(plan) = self.plans.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
            return Ok(plan.clone());
        }
        let selections = &required.selections;
        let parent_type = composite_type(&parameters.schema, &selections.type_name)?;
        let fragments = Arc::new(selections.fragments.clone());
        let builder = QueryPlanBuilder::new(parameters, &fragments, &required.variables_resolvers);
        let attribution = required.attribution.clone();
        let plan = builder.build(&selections.selections, parent_type, attribution, Some(required))?;
        Ok(self.plans.lock().unwrap_or_else(PoisonError::into_inner).entry(key).or_insert(plan).clone())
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

/// What the variables of a plan or fragment definition require.
type RequiredByVariables = IndexMap<RequiredSelectionSetId, Arc<RequiredSelectionSet>>;

/// Builds one plan. The plans that it needs are built when they are executed, see `RequiredPlans`.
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
    /// The child plans of the fields so far, by the parent type and name of the field. A
    /// query can select a field many times, and there is a child plan for each type that implements an interface.
    child_plans: HashMap<(Name, Name), Arc<[FieldChildPlan]>>,
    /// The fragments that were planned so far, by name.
    planned_fragments: IndexMap<Name, Arc<FragmentDefinition>>,
    /// The fragments that the current selection is in.
    active_fragments: Vec<Name>,
}

impl<'a> QueryPlanBuilder<'a> {
    /// A builder for a plan whose selections spread `fragments`.
    fn new(
        parameters: &'a Parameters,
        fragments: &'a Arc<FragmentDefinitions>,
        variables_resolvers: &'a [Arc<dyn VariablesResolver>],
    ) -> Self {
        let by_variable = |resolver: &'a Arc<dyn VariablesResolver>| {
            resolver.variable_names().into_iter().map(move |name| (name, resolver))
        };
        Self {
            parameters,
            fragment_schema: &parameters.schema,
            fragments,
            variables_resolvers,
            resolver_by_variable: variables_resolvers.iter().flat_map(by_variable).collect(),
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
        let mut dependencies = RequiredByVariables::default();
        let scope = self.root_scope(parent_type)?;
        let selection_set = self.selection_set(selections, &scope, &mut dependencies)?;
        let fragments = Fragments { map: Arc::new(self.planned_fragments), source: self.fragments.clone() };
        let contains_defer = selection_set.contains_defer_directive()
            || fragments.map.values().any(|fragment| fragment.selection_set.contains_defer_directive());
        let has_fixed_fields = !contains_defer
            && selection_set.has_fixed_fields()
            && fragments
                .map
                .values()
                .all(|fragment| are_fixed(&fragment.variable_references) && fragment.selection_set.has_fixed_fields());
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
            required_by_variables: dependencies.into_values().collect(),
            attribution,
            variable_definitions,
            required_selection_set_id: required.map(|required| required.id),
            is_for_checker: required.is_some_and(|required| required.for_checker),
            contains_defer,
            has_fixed_fields,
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
        dependencies: &mut RequiredByVariables,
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

    /// What the resolvers and checkers of a field require. There can be some for each of the object types that
    /// `parent_type` stands for. All selections of the field share it.
    fn child_plans_of(
        &mut self,
        parent_type: &Name,
        parent_types: &MaskedSet<Name>,
        field_name: &Name,
    ) -> Arc<[FieldChildPlan]> {
        let key = (parent_type.clone(), field_name.clone());
        if let Some(known) = self.child_plans.get(&key) {
            return known.clone();
        }
        let mut child_plans = Vec::new();
        for object_type in parent_types.iter() {
            for required in self.parameters.registry.for_field(object_type, field_name) {
                child_plans.push(FieldChildPlan {
                    required,
                    origin_coordinate: Coordinate::new(object_type.as_str(), field_name.as_str()),
                });
            }
        }
        let child_plans: Arc<[_]> = child_plans.into();
        self.child_plans.insert(key, child_plans.clone());
        child_plans
    }

    /// Plans a field with what is below it and adds it to `result`.
    ///
    /// A field that can never be collected is left out. If that is because of `@skip` or `@include`,
    /// its result key is recorded as conditionally excluded.
    /// Fails if the field is not in the schema.
    fn field(
        &mut self,
        field: &Node<ast::Field>,
        scope: &Scope,
        result: &mut SelectionSet,
        dependencies: &mut RequiredByVariables,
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
        self.plan_variables(&variable_references, dependencies);
        let children = self.child_plans_of(parent_type, possible_parent_types, &field.name);
        let has_resolver = parameters.dispatcher_registry.field_resolvers.get(parent_type, &field.name).is_some();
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
        result.selections.push(Selection::Field(Arc::new(Field {
            result_key: field.response_name().clone(),
            constraints,
            field: field.clone(),
            selection_set,
            child_plans: children,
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
        dependencies: &mut RequiredByVariables,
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
        self.plan_variables(&variable_references, dependencies);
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
        dependencies: &mut RequiredByVariables,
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
        self.plan_variables(&variable_references, dependencies);
        let planned = self.fragment_definition(definition, type_condition)?;
        dependencies.extend(planned.required_by_variables.iter().map(|required| (required.id, required.clone())));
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
        let mut dependencies = RequiredByVariables::default();
        let variable_references = variable_references(&[], &definition.directives)?;
        self.plan_variables(&variable_references, &mut dependencies);
        let scope = self.root_scope(type_condition)?;
        self.active_fragments.push(definition.name.clone());
        let selection_set = self.selection_set(&definition.selection_set, &scope, &mut dependencies);
        self.active_fragments.pop();
        let planned = Arc::new(FragmentDefinition {
            selection_set: Arc::new(selection_set?),
            definition: definition.clone(),
            required_by_variables: dependencies.into_values().collect(),
            variable_references,
        });
        self.planned_fragments.insert(definition.name.clone(), planned.clone());
        Ok(planned)
    }

    /// Adds what the resolvers of these variables require. The variables below a selection are not
    /// included, because they are added with the selections that use them.
    fn plan_variables(&self, references: &[SelectionVariableReference], dependencies: &mut RequiredByVariables) {
        let names: IndexSet<&str> = references.iter().map(|reference| reference.name.as_str()).collect();
        for name in names {
            let resolver = self.resolver_by_variable.get(name).copied();
            if let Some(required) = resolver.and_then(|resolver| resolver.required_selection_set()) {
                dependencies.insert(required.id, required.clone());
            }
        }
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
                    if let Some(definition) = fragments.map.get(&spread.name).filter(|_| is_new) {
                        add(&definition.variable_references);
                        to_visit.push(&definition.selection_set);
                    }
                }
            }
        }
    }
    names
}
