//! Everything that the engine knows at one place of an execution.
//!
//! `ExecutionParameters` are passed to every step of `field_resolver` and `field_completer`. They hold
//! what belongs to the request (`RequestState`), what belongs to the operation (`Constants`) and what
//! changes from place to place: the current object and its results, the plan and selection set, and the
//! path and type (`ExecutionStepInfo`). Each move makes new parameters with a `for_...` method and records where it came from in `ExecutionOrigin`, so that the caller and the
//! enclosing objects can be found again.
use std::any::Any;
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::OperationType;
use apollo_compiler::Name;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::{ExecutionHandle, FieldExecutionScope};
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::exceptions::SubqueryExecutionException;
use crate::api::execution_attribution::{AttributionType, ExecutionAttribution};
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::dataloader::waits::CallId;
use crate::runtime::execution::collect_fields::{CachedCollectFields, CachedCollectSubfields, CollectedField};
use crate::runtime::execution::context::{EngineExecutionContextImpl, RequestState};
use crate::runtime::execution::error_accumulator::ErrorAccumulator;
use crate::runtime::execution::field_helpers::ResolverSelections;
use crate::runtime::execution::needed_fields::NeededFields;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::step_info::{ExecutionStepInfo, SharedArguments};
use crate::runtime::incremental::defer::{DeferMap, DeferUsageSet, GroupIds};
use crate::runtime::object_data::lazy::as_node;
use crate::runtime::query_plan::{QueryPlan, QueryPlanIndex, SelectionSet};
use crate::runtime::resolvers::exception_handler::DataFetcherExceptionHandler;

/// How many operations of resolvers can be within each other. One that has no end would take all memory.
const MAX_OPERATION_DEPTH: usize = 100;

/// Where a child plan puts its results.
#[derive(Clone)]
pub enum ChildQueryPlanTarget {
    /// The results of the object whose fields are executed.
    CurrentObjectResult,
    /// The results of the query type.
    CurrentQueryResult,
    /// The given results.
    ExplicitObjectResult(ObjectEngineResult),
    /// New results, for an operation within the operation.
    IsolatedRootResults {
        /// The results of the root type of the inner operation. They become the root of the child plan.
        root_result: ObjectEngineResult,
        /// The results of the query type, for plans on it.
        query_result: ObjectEngineResult,
    },
    /// The object that the current field resolved to, for the access check of its type.
    ResolvedFieldObjectResult {
        /// The results of that object.
        object_result: ObjectEngineResult,
        /// The value that the fields of that object are read from.
        source: EngineValue,
    },
}

/// How the execution came to these parameters. Always from others, except at the root.
#[derive(Clone)]
pub enum ExecutionOrigin {
    /// The root of the client's operation.
    Root,
    /// From an object to one of its fields.
    Field(Arc<ExecutionParameters>),
    /// From a field to the object it resolved to.
    ObjectTraversal(Arc<ExecutionParameters>),
    /// From the place that launched a child plan to the root of that plan, with where its results go.
    ChildQueryPlan(Arc<ExecutionParameters>, ChildQueryPlanTarget),
}

/// What stays the same during an operation.
///
/// Most of it belongs to the engine, so all requests share it. Copying this counts up what is shared, which is slow
/// when several threads do it at once. So a request has one of these, and its places share that.
#[derive(Clone)]
pub struct Constants {
    /// The operation of the client.
    pub operation: Arc<OperationContext>,
    /// The results of the root type of the operation. Replaced for an operation within the operation.
    pub root_engine_result: ObjectEngineResult,
    /// Where new asynchronous work is started. Replaced for a part of the request.
    pub scope: RequestScope,
    /// Collects the fields of an object from a selection set, with a cache.
    pub collect_fields: Arc<CachedCollectFields>,
    /// Only used with incremental delivery.
    pub collect_subfields: Arc<CachedCollectSubfields>,
    /// The ids of the `@defer` groups of the operation.
    pub group_ids: Arc<GroupIds>,
    /// Whether parts of the result can come later: the client accepts that, and its operation has a `@defer`.
    /// Otherwise there is one result, and the operation runs as if the client accepted only that.
    pub can_deliver_in_parts: bool,
    /// What is selected on the fields, as their resolvers see it.
    pub resolver_selections: Arc<ResolverSelections>,
    /// Turns the failure of a data fetcher into GraphQL errors.
    pub exception_handler: Arc<dyn DataFetcherExceptionHandler>,
}

/// The operation of the client. Upstream: graphql-java's `ExecutionContext`.
pub struct OperationContext {
    /// Query, mutation or subscription.
    pub operation_type: OperationType,
    /// The name of the operation, if the client gave it one.
    pub operation_name: Option<String>,
    /// The variables of the client, coerced to the types that the operation declares.
    pub coerced_variables: Arc<JsonMap>,
    /// Whether a null that is not allowed makes the object around it null.
    pub propagates_nulls: bool,
    /// What the fields of the root type are read from.
    pub root: EngineValue,
}

/// What a `@parent` field resolves to. The engine goes on with the parameters of that object.
pub struct ParentFieldValue {
    /// The parameters of the object that contains the object with the `@parent` field.
    pub parameters: Arc<ExecutionParameters>,
}
impl ParentFieldValue {
    /// The parent that an opaque value holds, if it is one.
    pub fn of(value: &EngineValue) -> Option<&Self> {
        match value {
            EngineValue::Opaque(value) => value.downcast_ref(),
            _ => None,
        }
    }
}

/// What stays the same while one plan is executed: that of the operation, or a child plan.
#[derive(Clone)]
pub struct PlanParameters {
    /// The plan that is executed.
    pub query_plan: Arc<QueryPlan>,
    /// Finds the plans of required selection sets by id, for this plan and those it came from.
    pub query_plan_index: QueryPlanIndex,
    /// Whether the client wrote what this plan selects. A resolver or an access check asks for the rest.
    pub is_from_client: bool,
    /// The variables of the plan. A child plan has its own.
    pub coerced_variables: Arc<JsonMap>,
    /// The arguments that follow from the variables.
    pub arguments: Arc<SharedArguments>,
    /// The results of the query type, for required selections on it.
    pub query_engine_result: ObjectEngineResult,
    /// Collects the errors of the plan. A child plan has its own.
    pub error_accumulator: Arc<ErrorAccumulator>,
    /// What the plan is executed for, such as a resolver or a checker. `None` for the operation.
    pub attribution: Option<ExecutionAttribution>,
    /// Replaces the caller that follows from the origin.
    pub caller_override: Option<Caller>,
    /// What is needed of each object, if this is the plan of an operation and a selective resolver asked for it.
    pub needed_fields: Arc<OnceLock<Arc<NeededFields>>>,
    /// The call of a resolver that executes this and waits for it, if one does.
    pub for_call: Option<CallId>,
    /// How many operations of resolvers this is within.
    pub operation_depth: usize,
}

/// The state of an execution at one place: a field, a list item, an object or the root of a plan.
///
/// Immutable. Going to a field or an object makes new parameters that remember the old ones.
#[derive(Clone)]
pub struct ExecutionParameters {
    /// What belongs to the request.
    pub request: Arc<RequestState>,
    /// What stays the same during the operation. One pointer, since each place in the response copies it.
    pub constants: Arc<Constants>,
    /// What stays the same during the current plan. One pointer, for the same reason.
    pub plan: Arc<PlanParameters>,
    /// The results of the object whose fields are executed.
    pub current_object_engine_result: ObjectEngineResult,
    /// Whether a resolver returned the current object, or one around it. A field that is missing from the object
    /// is reported then.
    pub is_from_resolver: bool,
    /// The value that the fields are read from.
    pub source: EngineValue,
    /// The path, the type and the field of this place.
    pub step_info: Arc<ExecutionStepInfo>,
    /// The selections on the current object.
    pub selection_set: Arc<SelectionSet>,
    /// The parameters that these were made from.
    pub origin: ExecutionOrigin,
    /// The field that is executed. `None` at the root of a plan.
    pub field: Option<Arc<CollectedField>>,
    /// The `@defer`s that the current fields are delivered with. Empty for the first result.
    pub defer_usages: Arc<DeferUsageSet>,
    /// The groups of the `@defer`s around the current object.
    pub defer_map: DeferMap,
    /// Whether this is in a child plan, and not in the plan of the operation.
    pub is_child_plan: bool,
}
impl ExecutionHandle for ExecutionParameters {}

/// The results that a child plan works on, as `child_plan_results` picks them for a target.
struct ChildPlanResults {
    /// Whether the plan is on the query type.
    is_query_plan: bool,
    /// The results that the fields of the plan are written to.
    current: ObjectEngineResult,
    /// The results of the query type for the plan.
    query: ObjectEngineResult,
}

impl ExecutionParameters {
    /// The parameters behind a handle that was given to module code. Fails if the handle comes from
    /// another engine.
    pub fn from_handle(handle: &Arc<dyn ExecutionHandle>) -> Result<Arc<Self>, Throwable> {
        let handle: Arc<dyn Any + Send + Sync> = handle.clone();
        handle.downcast().map_err(|_| SubqueryExecutionException::invalid_execution_handle().into())
    }

    /// The path of this place in the response.
    pub fn path(&self) -> &ResultPath {
        &self.step_info.path
    }
    /// The schema that the operation is executed against.
    pub fn schema(&self) -> &EngineSchema {
        &self.request.active_schema
    }
    /// Where new asynchronous work of this execution is started.
    pub fn scope(&self) -> &RequestScope {
        &self.constants.scope
    }
    /// The same, but new work belongs to this part of the request.
    pub fn in_scope(&self, scope: RequestScope) -> Arc<Self> {
        Arc::new(Self { constants: Arc::new(Constants { scope, ..Constants::clone(&self.constants) }), ..self.clone() })
    }
    /// The same place, with other values for the plan.
    pub fn with_plan(&self, plan: PlanParameters) -> Arc<Self> {
        Arc::new(Self { plan: Arc::new(plan), ..self.clone() })
    }
    /// The same place, for an operation that a resolver executes here. Fails if there are too many within each other.
    pub fn for_operation(&self) -> Result<Arc<Self>, Throwable> {
        let operation_depth = self.plan.operation_depth + 1;
        if operation_depth > MAX_OPERATION_DEPTH {
            let message = format!(
                "Resolvers started more than {MAX_OPERATION_DEPTH} operations within each other. Probably a resolver \
                 leads to itself, through `ctx.query`, `ctx.mutation` or a reference to a field"
            );
            return Err(SubqueryExecutionException::new(message, None).into());
        }
        Ok(self.with_plan(PlanParameters { operation_depth, ..PlanParameters::clone(&self.plan) }))
    }
    /// The same place, but what is required of the query type from here on is fetched again.
    pub fn with_new_query_result(&self) -> Arc<Self> {
        let query_engine_result = ObjectEngineResult::new(self.plan.query_engine_result.object_type().clone());
        self.request.add_result(&query_engine_result);
        self.with_plan(PlanParameters { query_engine_result, ..PlanParameters::clone(&self.plan) })
    }
    /// The field that is executed. Fails at the root of a plan.
    pub fn field(&self) -> Result<&Arc<CollectedField>, Throwable> {
        self.field.as_ref().ok_or_else(|| illegal_state("Expected parameters.field to be non-null.".into()))
    }
    /// The context for the module code that runs at this place.
    pub fn engine_execution_context(self: &Arc<Self>) -> EngineExecutionContextImpl {
        EngineExecutionContextImpl::for_execution(self.clone())
    }
    /// Whether this is the name of the query type of the schema.
    pub fn is_query_type(&self, type_name: &str) -> bool {
        self.schema().schema().schema_definition.query.as_ref().is_some_and(|root| root.name == type_name)
    }

    /// What module code at this place needs for selections of its own: the fragments and variables of
    /// the current plan, the attribution and the caller.
    pub fn field_scope(&self) -> FieldExecutionScope {
        FieldExecutionScope {
            // Fragments of required selections can have the same names as those of the client.
            fragments: self.plan.query_plan.fragments.source.clone(),
            variables: self.plan.coerced_variables.clone(),
            attribution: self.plan.query_plan.attribution.clone().unwrap_or_default(),
            caller: self.caller(),
        }
    }

    /// The resolver that caused this execution. `None` if no resolver was involved.
    ///
    /// Below an object it is the node resolver of that object, or the resolver of the field that
    /// returned it. In a child plan it is the caller of the place that launched the plan, or the
    /// resolver of that field if the plan is for a resolver.
    pub fn caller(&self) -> Option<Caller> {
        self.plan.caller_override.clone().or_else(|| match &self.origin {
            ExecutionOrigin::Root => None,
            ExecutionOrigin::Field(parameters) => parameters.caller(),
            ExecutionOrigin::ObjectTraversal(parameters) => {
                let node_resolver = self.node_resolver_caller();
                node_resolver.or_else(|| parameters.field_resolver_caller()).or_else(|| parameters.caller())
            }
            ExecutionOrigin::ChildQueryPlan(parameters, _) => parameters.caller().or_else(|| {
                let attribution = self.plan.query_plan.attribution.as_ref()?;
                let is_for_resolver = attribution.attribution_type() == Some(AttributionType::Resolver);
                parameters.field_resolver_caller().filter(|_| is_for_resolver)
            }),
        })
    }
    /// The resolver of the current field as a caller, if the field has one.
    fn field_resolver_caller(&self) -> Option<Caller> {
        let field_name = self.field.as_ref()?.field_name();
        let type_name = &self.step_info.object_type().ok()?.name;
        let resolver = self.request.dispatcher_registry.field_resolver(type_name, field_name)?;
        Some(caller(resolver.resolver_metadata(), type_name, Some(field_name)))
    }
    /// The node resolver of the current object as a caller, if the object is a node reference.
    fn node_resolver_caller(&self) -> Option<Caller> {
        let type_name = &as_node(&self.source)?.object_type().name;
        let resolver = self.request.dispatcher_registry.node_resolver(type_name)?;
        Some(caller(resolver.resolver_metadata(), type_name, None))
    }

    /// The parameters of the object that contains the current one, for `@parent` fields. `None` at the
    /// root. Fails if the chain of origins is not the one that the engine builds.
    pub fn nearest_object_ancestor(&self) -> Result<Option<Arc<Self>>, Throwable> {
        let owner_of_field = |parameters: &Self, what: &str| match &parameters.origin {
            ExecutionOrigin::Field(owner) => Ok(Some(owner.clone())),
            _ => Err(illegal_state(format!("Expected {what} to start from field execution parameters"))),
        };
        match &self.origin {
            ExecutionOrigin::Root => Ok(None),
            ExecutionOrigin::Field(parameters) => parameters.nearest_object_ancestor(),
            ExecutionOrigin::ObjectTraversal(parameters) => owner_of_field(parameters, "object traversal"),
            ExecutionOrigin::ChildQueryPlan(parameters, ChildQueryPlanTarget::ResolvedFieldObjectResult { .. })
                if !self.is_query_type(self.plan.query_plan.parent_type()) =>
            {
                owner_of_field(parameters, "resolved field child plan")
            }
            ExecutionOrigin::ChildQueryPlan(parameters, _) => parameters.nearest_object_ancestor(),
        }
    }

    /// Goes to a field of the current object.
    pub fn for_field(
        self: &Arc<Self>,
        object_type: &GraphQLObjectType,
        field: &Arc<CollectedField>,
    ) -> Result<Arc<Self>, Throwable> {
        Ok(Arc::new(Self {
            step_info: ExecutionStepInfo::for_field(self, object_type, field)?,
            field: Some(field.clone()),
            origin: ExecutionOrigin::Field(self.clone()),
            ..Self::clone(self)
        }))
    }

    /// Goes to an item of the list that the current field resolved to. Fails if the type is not a list.
    pub fn for_list_item(&self, index: usize) -> Result<Arc<Self>, Throwable> {
        Ok(Arc::new(Self { step_info: self.step_info.for_list_item(index)?, ..self.clone() }))
    }

    /// Goes to the object that the current field resolved to.
    ///
    /// `engine_result` holds the results of the object and `source` is the value that its fields are
    /// read from. Fails unless these are the parameters of a field, or if the field has no selection set.
    pub fn for_object_traversal(
        self: &Arc<Self>,
        field: &CollectedField,
        engine_result: &ObjectEngineResult,
        source: &EngineValue,
    ) -> Result<Arc<Self>, Throwable> {
        if !matches!(self.origin, ExecutionOrigin::Field(_)) {
            return Err(illegal_state("Expected object traversal to start from field execution parameters".into()));
        }
        Ok(Arc::new(Self {
            current_object_engine_result: engine_result.clone(),
            step_info: self.step_info.with_object_type(&engine_result.object_type().name),
            is_from_resolver: self.is_from_resolver || self.is_resolver_output(field, source)?,
            source: source.clone(),
            selection_set: selection_set(field)?,
            origin: ExecutionOrigin::ObjectTraversal(self.clone()),
            ..Self::clone(self)
        }))
    }
    /// Whether the value of the field was returned by a field or node resolver.
    fn is_resolver_output(&self, field: &CollectedField, source: &EngineValue) -> Result<bool, Throwable> {
        let registry = &self.request.dispatcher_registry;
        Ok(match as_node(source) {
            Some(node) => registry.node_resolver(&node.object_type().name).is_some(),
            None => registry.field_resolver(&self.step_info.object_type()?.name, field.field_name()).is_some(),
        })
    }

    /// Goes from a `@parent` field to the object that contains the current one. `parent` are the
    /// parameters of that object; its results, source and origin are used with the selections of `field`.
    pub fn for_parent_field_traversal(&self, field: &CollectedField, parent: &Self) -> Result<Arc<Self>, Throwable> {
        let engine_result = parent.current_object_engine_result.clone();
        Ok(Arc::new(Self {
            step_info: self.step_info.with_object_type(&engine_result.object_type().name),
            current_object_engine_result: engine_result,
            is_from_resolver: parent.is_from_resolver,
            source: parent.source.clone(),
            selection_set: selection_set(field)?,
            origin: parent.origin.clone(),
            ..self.clone()
        }))
    }

    /// The query result for plans on the query type, otherwise the current object.
    pub fn target_for_child_plan(&self, plan: &QueryPlan) -> Result<ChildQueryPlanTarget, Throwable> {
        let object_type = self.object_type_of(plan)?;
        Ok(match self.is_query_type(object_type) {
            true => ChildQueryPlanTarget::CurrentQueryResult,
            false => ChildQueryPlanTarget::CurrentObjectResult,
        })
    }
    /// The parent type of a plan. Fails if it is not an object type of the schema.
    fn object_type_of<'a>(&self, plan: &'a QueryPlan) -> Result<&'a Name, Throwable> {
        let parent_type = plan.parent_type();
        if self.schema().schema().get_object(parent_type).is_none() {
            let message = "Child QueryPlan must have a parent type of GraphQLObjectType";
            return Err(IllegalArgumentException(message.into()).into());
        }
        Ok(parent_type)
    }

    /// The current object and the query result that the variables of a child plan are read from.
    pub fn child_plan_variable_results(
        &self,
        plan: &QueryPlan,
        target: &ChildQueryPlanTarget,
    ) -> Result<(ObjectEngineResult, ObjectEngineResult), Throwable> {
        let results = self.child_plan_results(plan, target)?;
        let current = match target {
            ChildQueryPlanTarget::ResolvedFieldObjectResult { object_result, .. } => object_result.clone(),
            ChildQueryPlanTarget::IsolatedRootResults { .. } => results.current,
            _ => self.current_object_engine_result.clone(),
        };
        Ok((current, results.query))
    }
    /// The results that a child plan with this target writes to and reads the query type from. A plan
    /// on the query type always writes to the query results.
    fn child_plan_results(
        &self,
        plan: &QueryPlan,
        target: &ChildQueryPlanTarget,
    ) -> Result<ChildPlanResults, Throwable> {
        use ChildQueryPlanTarget::*;
        let is_query_plan = self.is_query_type(self.object_type_of(plan)?);
        let query = match target {
            IsolatedRootResults { query_result, .. } => query_result,
            _ => &self.plan.query_engine_result,
        };
        let current = match target {
            CurrentObjectResult => &self.current_object_engine_result,
            CurrentQueryResult => query,
            ExplicitObjectResult(result) => result,
            IsolatedRootResults { .. } | ResolvedFieldObjectResult { .. } if is_query_plan => query,
            IsolatedRootResults { root_result, .. } => root_result,
            ResolvedFieldObjectResult { object_result, .. } => object_result,
        };
        Ok(ChildPlanResults { is_query_plan, current: current.clone(), query: query.clone() })
    }

    /// Goes to the root of another plan, such as one for required selections. It has its own errors.
    ///
    /// `variables` are the resolved variables of the plan and `target` says where its results go. A
    /// plan on the query type starts at the root path with the root value of the operation. Other plans stay at the path of the current object. `@defer` does not apply in it.
    pub fn for_child_plan(
        self: &Arc<Self>,
        plan: &Arc<QueryPlan>,
        variables: Arc<JsonMap>,
        target: ChildQueryPlanTarget,
    ) -> Result<Arc<Self>, Throwable> {
        let ChildPlanResults { is_query_plan, current, query } = self.child_plan_results(plan, &target)?;
        let object_type = plan.parent_type();
        let operation = &self.constants.operation;
        let step_info = if is_query_plan {
            ExecutionStepInfo::root(object_type)
        } else {
            let is_at_object = matches!(target, ChildQueryPlanTarget::ResolvedFieldObjectResult { .. })
                || matches!(self.origin, ExecutionOrigin::ObjectTraversal(_));
            let parent = if is_at_object { Some(&self.step_info) } else { self.step_info.parent.as_ref() };
            let parent = parent.ok_or_else(|| {
                let message = "Expected parent ExecutionStepInfo to be non-null for object-type child QueryPlan not \
                               on root query type";
                illegal_state(message.into())
            })?;
            parent.with_nullable_object_type(object_type)
        };
        let mut constants = self.constants.clone();
        if let ChildQueryPlanTarget::IsolatedRootResults { root_result, .. } = &target {
            Arc::make_mut(&mut constants).root_engine_result = root_result.clone();
        }
        let arguments = match self.step_info.arguments() {
            Ok(own) => self.plan.arguments.of_child(plan, &own, &variables),
            Err(_) => Arc::default(),
        };
        Ok(Arc::new(Self {
            constants,
            plan: Arc::new(PlanParameters {
                query_plan: plan.clone(),
                query_plan_index: self.plan.query_plan_index.merge(&plan.index()),
                is_from_client: false,
                coerced_variables: variables,
                query_engine_result: query,
                error_accumulator: Arc::default(),
                attribution: plan.attribution.clone(),
                caller_override: self.plan.caller_override.clone(),
                needed_fields: Arc::default(),
                arguments,
                for_call: self.plan.for_call,
                operation_depth: self.plan.operation_depth,
            }),
            selection_set: plan.selection_set.clone(),
            step_info,
            current_object_engine_result: current,
            is_from_resolver: !is_query_plan && self.is_from_resolver,
            source: match &target {
                _ if is_query_plan => operation.root.clone(),
                ChildQueryPlanTarget::ResolvedFieldObjectResult { source, .. } => source.clone(),
                _ => self.source.clone(),
            },
            field: None,
            origin: ExecutionOrigin::ChildQueryPlan(self.clone(), target),
            is_child_plan: true,
            defer_usages: Arc::default(),
            defer_map: DeferMap::default(),
            ..Self::clone(self)
        }))
    }
}

/// The caller for a resolver of a field, or of a node type if `field_name` is `None`.
fn caller(resolver: &ResolverMetadata, type_name: &Name, field_name: Option<&Name>) -> Caller {
    Caller {
        module_name: resolver.module_metadata.as_ref().and_then(|module| module.name.clone()),
        type_name: type_name.to_string(),
        field_name: field_name.map(Name::to_string),
    }
}

/// The selections on a field. Fails if it has none.
fn selection_set(field: &CollectedField) -> Result<Arc<SelectionSet>, Throwable> {
    let selection_set = field.selection_set()?;
    selection_set.cloned().ok_or_else(|| illegal_state("Expected selection set to be non-null.".into()))
}

fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}
