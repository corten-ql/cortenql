//! Everything that the engine knows at one place of an execution.
//!
//! `ExecutionParameters` are passed to every step of `field_resolver` and `field_completer`. They hold
//! what belongs to the request (`RequestState`), what belongs to the operation (`Constants`) and what
//! changes from place to place: the current object and its results, the plan and selection set, the
//! path and type (`ExecutionStepInfo`), and the local context. Each move makes new parameters with a
//! `for_...` method and records where it came from in `ExecutionOrigin`, so that the caller and the
//! enclosing objects can be found again.
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::OperationType;
use apollo_compiler::Name;
use viaduct_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::{ExecutionHandle, FieldExecutionScope};
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::ErrorReporter;
use crate::api::exceptions::SubqueryExecutionException;
use crate::api::execution_attribution::{AttributionType, ExecutionAttribution};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::{CachedCollectFields, CachedCollectSubfields, CollectedField};
use crate::runtime::execution::composite_local_context::CompositeLocalContext;
use crate::runtime::execution::context::{EngineExecutionContextImpl, RequestState};
use crate::runtime::execution::error_accumulator::ErrorAccumulator;
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::step_info::ExecutionStepInfo;
use crate::runtime::incremental::defer::{DeferMap, DeferUsageSet, GroupIds};
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::mat::KeyTreeBuilders;
use crate::runtime::object_data::lazy::as_node;
use crate::runtime::query_plan::{QueryPlan, QueryPlanIndex, SelectionSet};
use crate::runtime::resolvers::exception_handler::DataFetcherExceptionHandler;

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

/// What stays the same during an operation. Cheap to clone.
#[derive(Clone)]
pub struct Constants {
    /// The operation of the client.
    pub operation: Arc<OperationContext>,
    /// The results of the root type of the operation. Replaced for an operation within the operation
    /// and for a shadow execution.
    pub root_engine_result: ObjectEngineResult,
    /// Where new asynchronous work is started. Replaced for a part of the request.
    pub scope: RequestScope,
    /// Collects the fields of an object from a selection set, with a cache.
    pub collect_fields: Arc<CachedCollectFields>,
    /// Only used with incremental delivery.
    pub collect_subfields: Arc<CachedCollectSubfields>,
    /// The ids of the `@defer` groups of the operation.
    pub group_ids: Arc<GroupIds>,
    /// Whether an object can wait for all of its fields, because the client deferred none.
    pub waits_for_fields_without_defer: bool,
    /// Builds the trees of fields that selective resolvers are asked for.
    pub key_tree_builders: Arc<KeyTreeBuilders>,
    /// Turns the failure of a data fetcher into GraphQL errors.
    pub exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    /// The hooks around the operation, its fields and its resolvers.
    pub instrumentation: Arc<dyn Instrumentation>,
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
    /// The local context at the root. Plans on the query type start with it again.
    pub local_context: CompositeLocalContext,
    /// What the fields of the root type are read from.
    pub root: EngineValue,
}

/// Added to the local context of an object that a resolver returned, so that fields missing from
/// it can be reported.
pub struct ResolverOutputContext {
    /// Receives the reports of missing fields.
    pub error_reporter: Arc<dyn ErrorReporter>,
    /// The request's setting of the same name, copied from `RequestState`.
    pub missing_field_errors_enabled: bool,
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

/// The state of an execution at one place: a field, a list item, an object or the root of a plan.
///
/// Immutable. Going to a field or an object makes new parameters that remember the old ones.
#[derive(Clone)]
pub struct ExecutionParameters {
    /// What belongs to the request. A shadow execution has its own.
    pub request: Arc<RequestState>,
    /// What stays the same during the operation.
    pub constants: Constants,
    /// The results of the object whose fields are executed.
    pub current_object_engine_result: ObjectEngineResult,
    /// The results of the query type, for required selections on it.
    pub query_engine_result: ObjectEngineResult,
    /// The variables of the current plan. A child plan has its own.
    pub coerced_variables: Arc<JsonMap>,
    /// The plan that is executed: that of the operation, or a child plan.
    pub query_plan: Arc<QueryPlan>,
    /// Finds the plans of required selection sets by id, for this plan and those it came from.
    pub query_plan_index: QueryPlanIndex,
    /// What resolvers above this place passed down to the ones below.
    pub local_context: CompositeLocalContext,
    /// The value that the fields are read from.
    pub source: EngineValue,
    /// The path, the type and the field of this place.
    pub step_info: Arc<ExecutionStepInfo>,
    /// The selections on the current object.
    pub selection_set: Arc<SelectionSet>,
    /// Collects the errors of the current plan. A child plan and a shadow execution have their own.
    pub error_accumulator: Arc<ErrorAccumulator>,
    /// The parameters that these were made from.
    pub origin: ExecutionOrigin,
    /// The field that is executed. `None` at the root of a plan.
    pub field: Option<Arc<CollectedField>>,
    /// Whether completion leaves out the results of access checks.
    pub bypass_checks_during_completion: bool,
    /// How the fields of the current object are resolved: by their resolvers or from the parent value.
    pub resolution_policy: ResolutionPolicy,
    /// What the current plan is executed for, such as a resolver or a checker. `None` for the operation.
    pub attribution: Option<ExecutionAttribution>,
    /// Keeps reruns of a resolver out of the batch that they may be needed for.
    pub mat_batch_depth: usize,
    /// The `@defer`s that the current fields are delivered with. Empty for the first result.
    pub defer_usages: Arc<DeferUsageSet>,
    /// The groups of the `@defer`s around the current object.
    pub defer_map: DeferMap,
    /// For everything below a field that is executed a second time, to compare the results.
    pub is_shadow_field_execution: bool,
    /// Whether this is in a child plan, and not in the plan of the operation.
    pub is_child_plan: bool,
    /// Replaces the caller that follows from the origin.
    pub caller_override: Option<Caller>,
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
    /// The parameters behind a handle that was given to tenant code. Fails if the handle comes from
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
        Arc::new(Self { constants: Constants { scope, ..self.constants.clone() }, ..self.clone() })
    }
    /// The field that is executed. Fails at the root of a plan.
    pub fn field(&self) -> Result<&Arc<CollectedField>, Throwable> {
        self.field.as_ref().ok_or_else(|| illegal_state("Expected parameters.field to be non-null.".into()))
    }
    /// The context for the tenant code that runs at this place.
    pub fn engine_execution_context(self: &Arc<Self>) -> EngineExecutionContextImpl {
        EngineExecutionContextImpl::for_execution(self.clone())
    }
    /// Whether this is the name of the query type of the schema.
    pub fn is_query_type(&self, type_name: &str) -> bool {
        self.schema().schema().schema_definition.query.as_ref().is_some_and(|root| root.name == type_name)
    }

    /// What tenant code at this place needs for selections of its own: the fragments and variables of
    /// the current plan, the resolution policy, the attribution and the caller.
    pub fn field_scope(&self) -> FieldExecutionScope {
        FieldExecutionScope {
            // Fragments of required selections can have the same names as those of the client.
            fragments: self.query_plan.fragments.source.clone(),
            variables: self.coerced_variables.clone(),
            resolution_policy: self.resolution_policy,
            attribution: self.query_plan.attribution.clone().unwrap_or_default(),
            caller: self.caller(),
        }
    }

    /// The resolver that caused this execution. `None` if no resolver was involved.
    ///
    /// Below an object it is the node resolver of that object, or the resolver of the field that
    /// returned it. In a child plan it is the caller of the place that launched the plan, or the
    /// resolver of that field if the plan is for a resolver.
    pub fn caller(&self) -> Option<Caller> {
        self.caller_override.clone().or_else(|| match &self.origin {
            ExecutionOrigin::Root => None,
            ExecutionOrigin::Field(parameters) => parameters.caller(),
            ExecutionOrigin::ObjectTraversal(parameters) => {
                let node_resolver = self.node_resolver_caller();
                node_resolver.or_else(|| parameters.field_resolver_caller()).or_else(|| parameters.caller())
            }
            ExecutionOrigin::ChildQueryPlan(parameters, _) => parameters.caller().or_else(|| {
                let attribution = self.query_plan.attribution.as_ref()?;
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
                if !self.is_query_type(self.query_plan.parent_type()) =>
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

    /// The same field, to run its resolver again for selections of another place.
    ///
    /// `plan` holds the selections to resolve, and `selection` is the place that needs them: its scope
    /// and variables are used. Fails unless these are the parameters of a field.
    pub fn for_field_materialization(
        &self,
        field: &Arc<CollectedField>,
        plan: &Arc<QueryPlan>,
        selection: &Self,
    ) -> Result<Arc<Self>, Throwable> {
        if !matches!(self.origin, ExecutionOrigin::Field(_)) {
            let message = "Expected field materialization to start from field execution parameters";
            return Err(illegal_state(message.into()));
        }
        Ok(Arc::new(Self {
            // The part of the request that ran the resolver first may be over.
            constants: Constants { scope: selection.scope().clone(), ..self.constants.clone() },
            coerced_variables: selection.coerced_variables.clone(),
            field: Some(field.clone()),
            query_plan: plan.clone(),
            selection_set: plan.selection_set.clone(),
            // An earlier call may wait for this one, so they must not be in the same batch.
            mat_batch_depth: selection.mat_batch_depth + 1,
            ..self.clone()
        }))
    }

    /// The same field for a second execution, which has its own results, errors and data loaders.
    /// Such an execution cannot use `@parent` fields, because those results are not separate.
    pub(crate) fn for_shadow_execution(
        &self,
        request: Arc<RequestState>,
        scope: RequestScope,
    ) -> Result<Arc<Self>, Throwable> {
        if self.field.is_none() {
            let message = "Shadow field execution requires execution parameters for a current field";
            return Err(illegal_state(message.into()));
        }
        if self.is_shadow_field_execution {
            return Err(illegal_state("Shadow field execution cannot be nested".into()));
        }
        let mut results: Vec<(&ObjectEngineResult, ObjectEngineResult)> = Vec::new();
        let mut fork = |result| {
            if let Some((_, fork)) = results.iter().find(|(original, _)| original.same(result)) {
                return fork.clone();
            }
            let fork = ObjectEngineResult::new(ObjectEngineResult::object_type(result).clone(), None);
            request.add_root_result(&fork);
            results.push((result, fork.clone()));
            fork
        };
        let root_engine_result = fork(&self.constants.root_engine_result);
        let query_engine_result = fork(&self.query_engine_result);
        let current_object_engine_result = fork(&self.current_object_engine_result);
        Ok(Arc::new(Self {
            constants: Constants { root_engine_result, scope, ..self.constants.clone() },
            request,
            query_engine_result,
            current_object_engine_result,
            error_accumulator: Arc::default(),
            is_shadow_field_execution: true,
            mat_batch_depth: 0,
            ..self.clone()
        }))
    }

    /// Goes to an item of the list that the current field resolved to. Fails if the type is not a list.
    pub fn for_list_item(&self, index: usize) -> Result<Arc<Self>, Throwable> {
        Ok(Arc::new(Self { step_info: self.step_info.for_list_item(index)?, ..self.clone() }))
    }

    /// Goes to the object that the current field resolved to.
    ///
    /// `engine_result` holds the results of the object and `source` is the value that its fields are
    /// read from. If the object has a materialization source, that decides the resolution policy.
    /// Fails unless these are the parameters of a field, or if the field has no selection set.
    pub fn for_object_traversal(
        self: &Arc<Self>,
        field: &CollectedField,
        engine_result: &ObjectEngineResult,
        local_context: &CompositeLocalContext,
        source: &EngineValue,
        resolution_policy: ResolutionPolicy,
    ) -> Result<Arc<Self>, Throwable> {
        if !matches!(self.origin, ExecutionOrigin::Field(_)) {
            return Err(illegal_state("Expected object traversal to start from field execution parameters".into()));
        }
        let mat_source = engine_result.mat_source();
        Ok(Arc::new(Self {
            current_object_engine_result: engine_result.clone(),
            step_info: self.step_info.with_object_type(&engine_result.object_type().name),
            local_context: match self.resolver_output_context(field, source)? {
                Some(output) => local_context.with::<ResolverOutputContext>(output),
                None => local_context.clone(),
            },
            source: source.clone(),
            selection_set: selection_set(field)?,
            origin: ExecutionOrigin::ObjectTraversal(self.clone()),
            resolution_policy: mat_source.map_or(resolution_policy, |source| source.field_resolution_policy()),
            ..Self::clone(self)
        }))
    }
    /// The context for reporting missing fields, if the object was returned by a field or node resolver.
    fn resolver_output_context(
        &self,
        field: &CollectedField,
        source: &EngineValue,
    ) -> Result<Option<ResolverOutputContext>, Throwable> {
        let registry = &self.request.dispatcher_registry;
        let is_resolver_output = match as_node(source) {
            Some(node) => registry.node_resolver(&node.object_type().name).is_some(),
            None => registry.field_resolver(&self.step_info.object_type()?.name, field.field_name()).is_some(),
        };
        Ok(is_resolver_output.then(|| ResolverOutputContext {
            error_reporter: self.request.missing_field_reporter.clone(),
            missing_field_errors_enabled: self.request.missing_field_errors_enabled,
        }))
    }

    /// Goes from a `@parent` field to the object that contains the current one. `parent` are the
    /// parameters of that object; its results, source and origin are used with the selections of `field`.
    pub fn for_parent_field_traversal(
        &self,
        field: &CollectedField,
        parent: &Self,
        local_context: &CompositeLocalContext,
        resolution_policy: ResolutionPolicy,
    ) -> Result<Arc<Self>, Throwable> {
        let engine_result = parent.current_object_engine_result.clone();
        Ok(Arc::new(Self {
            step_info: self.step_info.with_object_type(&engine_result.object_type().name),
            current_object_engine_result: engine_result,
            local_context: local_context.clone(),
            source: parent.source.clone(),
            selection_set: selection_set(field)?,
            origin: parent.origin.clone(),
            resolution_policy,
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
            _ => &self.query_engine_result,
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
    /// plan on the query type starts at the root path with the root value and local context of the
    /// operation. Other plans stay at the path of the current object. `@defer` does not apply in it.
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
            constants.root_engine_result = root_result.clone();
        }
        Ok(Arc::new(Self {
            constants,
            coerced_variables: variables,
            query_plan: plan.clone(),
            query_plan_index: self.query_plan_index.merge(&plan.index()),
            selection_set: plan.selection_set.clone(),
            error_accumulator: Arc::default(),
            step_info,
            current_object_engine_result: current,
            query_engine_result: query,
            local_context: if is_query_plan { &operation.local_context } else { &self.local_context }.clone(),
            source: match &target {
                _ if is_query_plan => operation.root.clone(),
                ChildQueryPlanTarget::ResolvedFieldObjectResult { source, .. } => source.clone(),
                _ => self.source.clone(),
            },
            field: None,
            origin: ExecutionOrigin::ChildQueryPlan(self.clone(), target),
            attribution: plan.attribution.clone(),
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
        tenant_name: resolver.tenant_metadata.as_ref().and_then(|tenant| tenant.name.clone()),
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
