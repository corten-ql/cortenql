//! The `Mat` of a selective field resolver.
//!
//! `execution::field_resolver` calls `FieldMat::source_for` for each object that such a resolver returns. The
//! first value becomes the first result of a new ledger, and later requests for more fields run the resolver
//! again through `Mat::materialize`.
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};

use super::helpers::{failed_result, materialized_object};
use super::{
    has_resolver, key_tree_below, materialization_exception, materialization_plan, CoverageFinder, HasResolver,
    KeyTree, LedgerMatSource, Mat, MatLedgerImpl, MatResult, MatSource, OutputFilter, SuppliedFields, VariableInliner,
};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::collect_fields::{CollectedField, FieldDetails};
use crate::runtime::execution::field_resolver::{fetch_again, prepare_plan_launch};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::{Field, SelectionSet};
use crate::runtime::resolvers::data_fetcher::as_fetcher_result;

/// An object as a resolver returned it.
type ObjectData = Arc<dyn EngineObjectData>;

/// Runs the resolver of a field again, for fields that its first call was not asked for.
pub struct FieldMat {
    /// Those of the first call.
    pub parameters: Arc<ExecutionParameters>,
    /// Keeps the fields that the value of the resolver is responsible for.
    pub filter: OutputFilter,
    /// How the fields of the value are resolved.
    pub resolution_policy: ResolutionPolicy,
    /// Which object this is for if the field gives a list, or nested lists.
    pub indices: Vec<usize>,
    /// The type of the object in the first call. A later call that gives another type fails.
    pub object_type: String,
}

impl FieldMat {
    /// The source of an object that the resolver of the field returned.
    ///
    /// Creates a ledger whose first result is `data`, covering everything that was selected below the field
    /// and passes the filter. `parameters` are those of the field, `indices` say where `data` is in a list
    /// value, and `supplied_fields` are fields with a resolver that the value has anyway.
    pub fn source_for(
        parameters: &Arc<ExecutionParameters>,
        data: &ObjectData,
        resolution_policy: ResolutionPolicy,
        indices: Vec<usize>,
        supplied_fields: Option<SuppliedFields>,
    ) -> Outcome<MatSource> {
        let filter = match resolution_policy {
            // Such a value is responsible for everything below it.
            ResolutionPolicy::ParentManaged => OutputFilter::unbounded(),
            ResolutionPolicy::Standard => OutputFilter::for_field(match supplied_fields.clone() {
                None => has_resolver(&parameters.request.dispatcher_registry),
                Some(supplied) => without_supplied(parameters, supplied),
            }),
        };
        let object_type = data.object_type().name.to_string();
        let mat =
            Self { parameters: parameters.clone(), filter: filter.clone(), resolution_policy, indices, object_type };
        let field = parameters.field()?;
        // A field counts as covered even if the resolver left it out. It would do that again.
        let coverage = key_tree_below(parameters, field, &filter)?;
        let first = mat.result(Some(data.clone()), coverage, parameters);

        let name = mat.name()?;
        let ledger = MatLedgerImpl::new(name, Box::new(mat), parameters.request.mat.field_value_reader.clone());
        ledger.initialize(first)?;
        Ok(MatSource::Ledger(LedgerMatSource {
            mat_filter: Arc::new(filter),
            field_resolution_policy: resolution_policy,
            supplied_fields,
            ..LedgerMatSource::new(Arc::new(ledger))
        }))
    }

    /// The coordinate of the field, for error messages.
    fn name(&self) -> Outcome<String> {
        let parent_type = &self.parameters.current_object_engine_result.object_type().name;
        Ok(format!("{parent_type}.{}", self.parameters.field()?.field_name()))
    }

    /// A result for `data` with this coverage, which can also find out what else `data` contains.
    fn result(&self, data: Option<ObjectData>, coverage: KeyTree, selection: &ExecutionParameters) -> MatResult {
        let finder = Arc::new(CoverageFinder {
            schema: selection.schema().clone(),
            selections: coverage.clone(),
            filter: self.filter.clone(),
            reader: selection.request.mat.field_value_reader.clone(),
            policy: self.resolution_policy,
        });
        let source = data.clone();
        let returned_coverage = move || {
            let (finder, data) = (finder.clone(), data.clone());
            async move { finder.find(data.as_ref()).await }.boxed()
        };
        MatResult { returned_coverage: Some(Box::new(returned_coverage)), ..MatResult::new(coverage, Ok(source)) }
    }

    /// Runs the resolver for the `requested` fields and picks the object at `indices` from its value.
    ///
    /// `selection` are the parameters of the read that needs the fields. Fails if the resolver returns a
    /// `DataFetcherResult`, if the value has no object at `indices`, or if the object has another type than
    /// the first time. A null object gives a result that covers `requested`.
    async fn fetch(&self, requested: &KeyTree, selection: &Arc<ExecutionParameters>) -> Outcome<MatResult> {
        let plan = materialization_plan(selection, requested)?;
        let field = with_selection_set(&self.parameters, &plan.selection_set)?;
        let parameters = self.parameters.for_field_materialization(&field, &plan, selection)?;
        let (raw, fetched) = fetch_again(&parameters, &field)?;
        if raw.wait().await.is_ok_and(|value| as_fetcher_result(&value).is_some()) {
            // It is not clear what its local context would be for.
            let message = "DataFetcherResult is not supported during selective field materialization; return data \
                           directly or throw an exception";
            return Err(materialization_exception(message.into(), Some(&parameters), None));
        }
        let data = materialized_object(&parameters, &fetched.wait().await?.value, &self.indices)?;
        let Some(data) = data else { return Ok(self.result(None, requested.clone(), selection)) };
        let (found, expected) = (&data.object_type().name, &self.object_type);
        if found != expected.as_str() {
            let message =
                format!("materialized field result diverged: expected object of type `{expected}`, found `{found}`");
            return Err(materialization_exception(message, None, None));
        }
        // The plan is for the object that lacks the fields. What it starts is part of this rerun.
        let selection = ExecutionParameters { mat_batch_depth: parameters.mat_batch_depth, ..(**selection).clone() };
        let selection = Arc::new(selection);
        let launch_after_record = prepare_plan_launch(&selection, &plan, requested)?;
        Ok(MatResult { launch_after_record, ..self.result(Some(data), requested.clone(), &selection) })
    }
}

impl Mat for FieldMat {
    fn materialize<'a>(
        &'a self,
        requested: &'a KeyTree,
        selection_handle: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<MatResult>> {
        async move {
            let selection = ExecutionParameters::from_handle(selection_handle)?;
            match self.fetch(requested, &selection).await {
                Err(failure) if !failure.is_cancellation() => {
                    Ok(failed_result(&self.name()?, requested, &selection, failure))
                }
                result => result,
            }
        }
        .boxed()
    }
}

/// The fields with a resolver, but not those that the value supplies.
fn without_supplied(parameters: &ExecutionParameters, supplied: SuppliedFields) -> HasResolver {
    let has_resolver = has_resolver(&parameters.request.dispatcher_registry);
    let schema = parameters.schema().clone();
    Arc::new(move |object_type, field_name| {
        let definition = schema.schema().get_object(object_type);
        has_resolver(object_type, field_name) && !definition.is_some_and(|definition| supplied(definition, field_name))
    })
}

/// The current field with other selections, and with the values of its variables. The selections can
/// have other variables.
fn with_selection_set(
    parameters: &ExecutionParameters,
    selection_set: &Arc<SelectionSet>,
) -> Outcome<Arc<CollectedField>> {
    let field_type = parameters.step_info.field_definition()?.ty.inner_named_type();
    let syntax = selection_set.to_ast_within(field_type, parameters.schema().schema());
    let field = VariableInliner::new(parameters)?.collected_field(parameters.field()?)?;
    let occurrences = field.occurrences().iter().map(|details| {
        let mut field = Field::clone(&details.field);
        field.field.make_mut().selection_set = syntax.clone();
        field.selection_set = Some(selection_set.clone());
        FieldDetails { field: Arc::new(field), ..details.clone() }
    });
    Ok(Arc::new(CollectedField::new(occurrences.collect(), parameters.schema().clone())))
}
