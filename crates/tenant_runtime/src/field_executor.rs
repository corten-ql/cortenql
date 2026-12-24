//! Adapts field resolvers of the tenant API to the executors that the engine calls.
//!
//! A [`FieldExecutor`] holds what the engine has to know about a resolver: its required selections, its
//! variables and its metadata. Its invoker, [`Unbatched`], [`Batched`] or [`Subscribing`], makes the contexts and calls the
//! resolver, and attributes failures to it.
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::ast::Definition;
use cortenql_engine::api::batch_execution_context::invocation_context_for;
use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::event_source::EventSource;
use cortenql_engine::api::execution_attribution::ExecutionAttribution;
use cortenql_engine::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use cortenql_engine::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSets};
use cortenql_engine::api::required_selection_set_support::{build_required_selection_sets, AssemblyInput};
use cortenql_engine::api::resolver_instrumentation::ResolverInstrumentationContext;
use cortenql_engine::api::resolver_metadata::{ResolverMetadata, ResolverType, TenantModuleMetadata};
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::api::variable_definitions::{
    VariableFromArgumentDefinitions, VariableFromFieldDefinitions, VariableFromFunctionDefinitions,
};
use cortenql_engine::api::variables_resolver::VariablesResolver;
use cortenql_errors::exceptions::{
    handle_tenant_errors_async, ErroneousFieldException, TenantResolverException, TenantUsageException,
};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::selections_parser::{
    find_entry_point_fragment, inline_reachable_fragments, normalize_to_fragment_document, ENTRY_POINT_FRAGMENT_NAME,
};
use cortenql_tenant_api::output_value::OutputValue;
use cortenql_tenant_api::reflect::{Field, GraphQLType};
use cortenql_tenant_api::resolver::{
    BatchFieldResolver, BatchedField, FieldResolver, ResolverField, SubscriptionField, SubscriptionResolver,
    UnbatchedField, VariablesProvider,
};
use cortenql_tenant_api::resolver_context::{FieldContext, ResolverContext, SubscriptionContext};
use futures_util::future::{BoxFuture, FutureExt};
use futures_util::stream::{self, StreamExt};

use crate::variables_provider_executor::VariablesProviderExecutor;

/// The resolver instrumentation of the request and its state, if there is one.
type Instrumentation<'a> = Option<&'a ResolverInstrumentationContext>;

/// How to call a field resolver: one object at a time or as a batch.
pub(crate) trait FieldInvoker<F: ResolverField>: Send + Sync + 'static {
    /// Whether the engine may pass several selectors at once.
    const IS_BATCHING: bool;
    /// The name of the Rust type of the resolver, for metadata and the attribution of errors.
    fn resolver_name() -> &'static str;
    /// Calls the resolver and gives a result for each selector. `Err` fails all of them.
    fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'_>,
    ) -> impl Future<Output = Result<FieldResults, Throwable>> + Send
    where
        Self: Sized;
}

/// The executor of one field resolver, as the engine sees it.
pub(crate) struct FieldExecutor<F, I> {
    invoker: I,
    id: String,
    metadata: ResolverMetadata,
    fragments: Arc<FragmentDefinitions>,
    required: RequiredSelectionSets,
    argument_variables: VariableFromArgumentDefinitions,
    object_field_variables: VariableFromFieldDefinitions,
    query_field_variables: VariableFromFieldDefinitions,
    function_variables: Option<Arc<dyn VariableFromFunctionDefinitions>>,
    marker: PhantomData<fn() -> F>,
}

impl<F: ResolverField, I: FieldInvoker<F>> FieldExecutor<F, I> {
    /// Parses the required selections with the named fragments of the module and sorts the variables by their
    /// source. Fails if the selections or the types of the variables provider are invalid.
    pub fn new(
        invoker: I,
        object_fragment: Option<&str>,
        query_fragment: Option<&str>,
        variables: Vec<SelectionSetVariable>,
        variables_provider: Option<VariablesProvider<F::Arguments>>,
        fragments: Arc<FragmentDefinitions>,
        tenant: TenantModuleMetadata,
    ) -> Result<Self, Throwable> {
        let name = I::resolver_name();
        let parse = |type_name: &str, fragment: Option<&str>| {
            fragment.map(|fragment| parse_requirement(type_name, fragment, &fragments)).transpose()
        };
        let object_selections = parse(<F::Parent as GraphQLType>::NAME, object_fragment)?;
        let query_selections = parse(<F::Query as GraphQLType>::NAME, query_fragment)?;
        // Without any selections there is nothing that could use variables.
        let has_selections = object_selections.is_some() || query_selections.is_some();
        let provider = variables_provider.filter(|_| has_selections).map(VariablesProviderExecutor::new);
        let provider = provider.transpose()?.map(Arc::new);

        let mut argument_variables = VariableFromArgumentDefinitions::default();
        let mut object_field_variables = VariableFromFieldDefinitions::default();
        let mut query_field_variables = VariableFromFieldDefinitions::default();
        for variable in &variables {
            let definitions = match variable {
                SelectionSetVariable::FromArgument { .. } => &mut argument_variables.variables,
                SelectionSetVariable::FromObjectField { .. } => &mut object_field_variables.variables,
                SelectionSetVariable::FromQueryField { .. } => &mut query_field_variables.variables,
            };
            definitions.insert(variable.name().to_owned(), variable.value_from_path().to_owned());
        }
        let required = build_required_selection_sets(AssemblyInput {
            object_selections,
            query_selections,
            variables,
            provider_resolvers: provider.iter().map(|it| it.clone() as Arc<dyn VariablesResolver>).collect(),
            attribution: Some(ExecutionAttribution::from_resolver(name)),
        })?;
        Ok(Self {
            invoker,
            id: format!("{}.{}", <F::Parent as GraphQLType>::NAME, <F as Field>::NAME),
            metadata: ResolverMetadata::for_modern(name, ResolverType::Field, Some(tenant)),
            fragments,
            required,
            argument_variables,
            object_field_variables,
            query_field_variables,
            function_variables: provider.map(|provider| provider as Arc<dyn VariableFromFunctionDefinitions>),
            marker: PhantomData,
        })
    }

    /// The context that the resolver gets for one selector.
    fn context(
        &self,
        engine: &Arc<dyn EngineExecutionContext>,
        selector: &FieldSelector,
    ) -> Result<FieldContext<F>, Throwable> {
        FieldContext::new(ResolverContext::new(engine.clone(), self.fragments.clone()), selector)
    }
}

/// Parses the required selections on `type_name`. They can use the named fragments of the module.
fn parse_requirement(
    type_name: &str,
    selections: &str,
    fragments: &FragmentDefinitions,
) -> Result<ParsedSelections, Throwable> {
    let mut document = normalize_to_fragment_document(selections, type_name, parse_document)?;
    // Among several fragments, the one called `Main` counts. The fragments of the module come later, so
    // the own one gets this name. Upstream does it when it assembles the config of the module.
    let own = find_entry_point_fragment(document.definitions.iter().filter_map(Definition::as_fragment_definition))?;
    let own_name = own.name.clone();
    for definition in &mut document.definitions {
        if let Definition::FragmentDefinition(fragment) = definition {
            if fragment.name == own_name {
                fragment.make_mut().name = ENTRY_POINT_FRAGMENT_NAME;
            }
        }
    }
    ParsedSelections::from_document(type_name, &inline_reachable_fragments(document, fragments))
}

impl<F: ResolverField, I: FieldInvoker<F>> FieldResolverExecutor for FieldExecutor<F, I> {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.required.object_selections.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.required.query_selections.as_ref()
    }
    fn argument_variables(&self) -> &VariableFromArgumentDefinitions {
        &self.argument_variables
    }
    fn object_field_variables(&self) -> &VariableFromFieldDefinitions {
        &self.object_field_variables
    }
    fn query_field_variables(&self) -> &VariableFromFieldDefinitions {
        &self.query_field_variables
    }
    fn variables_from_function_provider(&self) -> Option<&Arc<dyn VariableFromFunctionDefinitions>> {
        self.function_variables.as_ref()
    }
    fn is_selective(&self) -> bool {
        F::IS_SELECTIVE
    }
    fn resolver_id(&self) -> &str {
        &self.id
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        I::IS_BATCHING
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'a>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        self.invoker.invoke(self, selectors, context, instrumentation).boxed()
    }
}

// Derived implementations of `Clone` would ask the same of `R`.
/// Calls a resolver for one object or node at a time.
pub(crate) struct Unbatched<R>(pub Arc<R>);
impl<F: UnbatchedField, R: FieldResolver<F>> FieldInvoker<F> for Unbatched<R> {
    const IS_BATCHING: bool = false;

    fn resolver_name() -> &'static str {
        R::resolver_name()
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
        _: Instrumentation<'_>,
    ) -> Result<FieldResults, Throwable> {
        let selector = single(selectors)?;
        let resolve = async {
            let context = executor.context(context, selector)?;
            let value = handle_tenant_errors_async(R::resolver_name(), async { self.0.resolve(context.clone()).await });
            value.await?.to_engine(&context)
        };
        Ok(FieldResults::from_iter([(selector.clone(), resolve.await)]))
    }
}

impl<R> Clone for Unbatched<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// Calls the resolver of a subscription field, which gives a stream of events.
pub(crate) struct Subscribing<R>(pub Arc<R>);
impl<F: SubscriptionField, R: SubscriptionResolver<F>> FieldInvoker<F> for Subscribing<R> {
    const IS_BATCHING: bool = false;

    fn resolver_name() -> &'static str {
        R::resolver_name()
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
        _: Instrumentation<'_>,
    ) -> Result<FieldResults, Throwable> {
        let selector = single(selectors)?;
        let start = async {
            let context = ResolverContext::new(context.clone(), executor.fragments.clone());
            let context = SubscriptionContext::<F>::new(context, selector)?;
            let events =
                handle_tenant_errors_async(R::resolver_name(), async { self.0.subscribe(context.clone()).await })
                    .await?;
            context.stream_runs();
            let events = stream::try_unfold((events, context), |(mut events, context)| async {
                // The stream is code of the tenant too, and it can panic.
                let next = async { events.next().await.transpose() };
                let Some(event) = handle_tenant_errors_async(R::resolver_name(), next).await? else { return Ok(None) };
                Ok(Some((event.to_engine(&context)?, (events, context))))
            });
            Ok(EventSource::value(events.boxed()))
        };
        Ok(FieldResults::from_iter([(selector.clone(), start.await)]))
    }
}

impl<R> Clone for Subscribing<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// The only selector. Fails with an `IllegalArgumentException` if there is not exactly one.
pub(crate) fn single<T>(selectors: &[T]) -> Result<&T, Throwable> {
    let [selector] = selectors else {
        let count = selectors.len();
        let message = format!("Unbatched resolver should only receive single selector, got {count}");
        return Err(IllegalArgumentException(message).into());
    };
    Ok(selector)
}

/// Calls a resolver with all objects or nodes of a batch.
pub(crate) struct Batched<R>(pub Arc<R>);
impl<F: BatchedField, R: BatchFieldResolver<F>> FieldInvoker<F> for Batched<R> {
    const IS_BATCHING: bool = true;

    fn resolver_name() -> &'static str {
        R::resolver_name()
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
        instrumentation: Instrumentation<'_>,
    ) -> Result<FieldResults, Throwable> {
        let (id, metadata, count) = (&executor.id, &executor.metadata, selectors.len());
        if let Some(it) = instrumentation {
            it.instrumentation.on_batch_resolver_dispatch(metadata, count, Some(&it.state));
        }
        let contexts: Result<Vec<_>, Throwable> = selectors
            .iter()
            .map(|selector| executor.context(&invocation_context_for(context, &**selector)?, selector))
            .collect();
        let contexts = contexts?;
        let results = handle_tenant_errors_async(R::resolver_name(), async {
            if let Some(it) = instrumentation {
                it.instrumentation.on_batch_resolver_invocation(metadata, count, Some(&it.state));
            }
            self.0.batch_resolve(contexts.clone()).await
        });
        let results = results.await?;
        if results.len() != count {
            let message = format!(
                "The batchResolve function in the field resolver for {id} was given a batch of size {count} but \
                 returned {} elements",
                results.len()
            );
            return Err(TenantResolverException::new(TenantUsageException::new(message, None).into(), id).into());
        }
        let results = results.into_iter().zip(&contexts).map(|(value, context)| -> Result<EngineValue, Throwable> {
            value.and_then(|value| value.to_engine(context)).map_err(|error| attributed_to_resolver(error, id))
        });
        Ok(selectors.iter().cloned().zip(results).collect())
    }
}

impl<R> Clone for Batched<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// Wraps the failure of one item of a batch as a failure of the resolver, unless it is already classified or
/// carries the errors of a field.
pub(crate) fn attributed_to_resolver(error: Throwable, resolver: &str) -> Throwable {
    if error.is_passthrough() || error.is::<ErroneousFieldException>() {
        error
    } else {
        TenantResolverException::new(error, resolver).into()
    }
}
