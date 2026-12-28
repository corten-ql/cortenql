//! Adapts field resolvers of [`api`](crate::api) to the executors that the engine calls.
//!
//! A [`FieldExecutor`] holds what the engine has to know about a resolver: its required selections, its
//! variables and its metadata. Its invoker, [`Unbatched`], [`Batched`] or [`Subscribing`], makes the contexts and calls the
//! resolver, and attributes failures to it.
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::api::output_value::OutputValue;
use crate::api::reflect::{Field, GraphQLType};
use crate::api::resolver::{
    BatchFieldContext, BatchFieldResult, BatchedField, FieldResult, ResolverField, SubscriptionField,
    SubscriptionResult, UnbatchedField, VariablesProvider,
};
use crate::api::resolver_context::{FieldContext, ResolverContext, SubscriptionContext};
use apollo_compiler::ast::{Definition, Document};
use cortenql_engine::api::batch_execution_context::invocation_context_for;
use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::event_source::EventSource;
use cortenql_engine::api::execution_attribution::ExecutionAttribution;
use cortenql_engine::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use cortenql_engine::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSets};
use cortenql_engine::api::required_selection_set_support::{build_required_selection_sets, AssemblyInput};
use cortenql_engine::api::resolver_metadata::{ModuleMetadata, ResolverMetadata, ResolverType};
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::api::variable_definitions::{VariableFromArgumentDefinitions, VariableFromFieldDefinitions};
use cortenql_engine::api::variables_resolver::VariablesResolver;
use cortenql_errors::exceptions::{
    handle_module_errors_async, ErroneousFieldException, ResolverException, UsageException,
};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::selections_parser::{
    classify_requirement, find_entry_point_fragment, inline_reachable_fragments, normalize_to_fragment_document,
    ENTRY_POINT_FRAGMENT_NAME,
};
use futures_util::future::{BoxFuture, FutureExt};
use futures_util::stream::{self, BoxStream, StreamExt};

use crate::runtime::variables_provider_executor::VariablesProviderExecutor;

/// How to call a field resolver: one object at a time or as a batch.
pub(crate) trait FieldInvoker<F: ResolverField>: Send + Sync + 'static {
    /// Whether the engine may pass several selectors at once.
    const IS_BATCHING: bool;
    /// The path of the function, for metadata and the attribution of errors.
    fn resolver_name(&self) -> &'static str;
    /// Calls the resolver and gives a result for each selector. `Err` fails all of them.
    fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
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
        module: ModuleMetadata,
    ) -> Result<Self, Throwable> {
        let name = invoker.resolver_name();
        let parent_type = <F::Parent as GraphQLType>::NAME;
        let query_type = <F::Query as GraphQLType>::NAME;
        let object_selections = parse_requirement(parent_type, parent_type == query_type, object_fragment, &fragments)?;
        let query_selections = parse_requirement(query_type, true, query_fragment, &fragments)?;

        // Without any selections there is nothing that could use variables.
        let has_selections = object_selections.is_some() || query_selections.is_some();
        let mut provider_resolvers: Vec<Arc<dyn VariablesResolver>> = vec![];
        if let Some(provider) = variables_provider.filter(|_| has_selections) {
            provider_resolvers.push(Arc::new(VariablesProviderExecutor::new(provider)?));
        }

        let mut argument_variables = VariableFromArgumentDefinitions::default();
        let mut object_field_variables = VariableFromFieldDefinitions::default();
        let mut query_field_variables = VariableFromFieldDefinitions::default();
        for variable in &variables {
            let same_source = match variable {
                SelectionSetVariable::FromArgument { .. } => &mut argument_variables.variables,
                SelectionSetVariable::FromObjectField { .. } => &mut object_field_variables.variables,
                SelectionSetVariable::FromQueryField { .. } => &mut query_field_variables.variables,
            };
            same_source.insert(variable.name().to_owned(), variable.value_from_path().to_owned());
        }

        let required = build_required_selection_sets(AssemblyInput {
            object_selections,
            query_selections,
            variables,
            provider_resolvers,
            attribution: Some(ExecutionAttribution::from_resolver(name)),
        })?;
        Ok(Self {
            invoker,
            id: format!("{parent_type}.{}", <F as Field>::NAME),
            metadata: ResolverMetadata::new(name, ResolverType::Field, Some(module)),
            fragments,
            required,
            argument_variables,
            object_field_variables,
            query_field_variables,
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

/// Parses the required selections on `type_name`, if there are any. They can use the named fragments of the module.
fn parse_requirement(
    type_name: &str,
    is_query: bool,
    selections: Option<&str>,
    fragments: &FragmentDefinitions,
) -> Result<Option<ParsedSelections>, Throwable> {
    let Some(selections) = selections else { return Ok(None) };
    let form = classify_requirement(selections, is_query);
    let mut document = normalize_to_fragment_document(selections, form, type_name, |text| {
        let document = parse_document(text)?;
        check_no_default_values(&document)?;
        Ok(document)
    })?;
    rename_entry_point_to_main(&mut document)?;
    let document = inline_reachable_fragments(document, fragments);
    Ok(Some(ParsedSelections::from_document(type_name, &document)?))
}

/// Gives the fragment with the selections of the resolver the name `Main`. Fails if it is not clear which one it is.
///
/// Among several fragments, the one called `Main` counts. The fragments of the module come later, so the own one gets
/// this name. Upstream does it when it assembles the config of the module.
fn rename_entry_point_to_main(document: &mut Document) -> Result<(), Throwable> {
    let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
    let entry_point = find_entry_point_fragment(fragments)?.name.clone();
    for definition in &mut document.definitions {
        if let Definition::FragmentDefinition(fragment) = definition {
            if fragment.name == entry_point {
                fragment.make_mut().name = ENTRY_POINT_FRAGMENT_NAME;
            }
        }
    }
    Ok(())
}

/// Fails if an operation declares a default value for a variable. The variables of required selections get their values
/// from the resolver, so it would be ignored.
fn check_no_default_values(document: &Document) -> Result<(), Throwable> {
    for operation in document.definitions.iter().filter_map(Definition::as_operation_definition) {
        for variable in &operation.variables {
            if variable.default_value.is_some() {
                let message = format!(
                    "${} of the required selections cannot have a default value. Give one to the argument that the \
                     value comes from, or compute the value",
                    variable.name
                );
                return Err(IllegalArgumentException(message).into());
            }
        }
    }
    Ok(())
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
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        self.invoker.invoke(self, selectors, context).boxed()
    }
}

// Derived implementations of `Clone` would ask the same of `R`.
/// Calls a resolver for one object or node at a time.
pub(crate) struct Unbatched<R> {
    /// The path of the function.
    pub name: &'static str,
    pub function: Arc<R>,
}
impl<F: UnbatchedField, R, O> FieldInvoker<F> for Unbatched<R>
where
    R: Fn(FieldContext<F>) -> O + Send + Sync + 'static,
    O: Future<Output = FieldResult<F>> + Send,
{
    const IS_BATCHING: bool = false;

    fn resolver_name(&self) -> &'static str {
        self.name
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<FieldResults, Throwable> {
        let selector = single(selectors)?;
        let result = self.resolve_field(executor, selector, context).await;
        Ok(FieldResults::from_iter([(selector.clone(), result)]))
    }
}

impl<R> Unbatched<R> {
    /// Calls the resolver for one object, and gives the value of the field for the engine.
    async fn resolve_field<F: UnbatchedField, O>(
        &self,
        executor: &FieldExecutor<F, Self>,
        selector: &FieldSelector,
        engine: &Arc<dyn EngineExecutionContext>,
    ) -> Result<EngineValue, Throwable>
    where
        R: Fn(FieldContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = FieldResult<F>> + Send,
    {
        let context = executor.context(engine, selector)?;
        let value = handle_module_errors_async(self.name, async { (self.function)(context.clone()).await }).await?;
        value.to_engine(&context)
    }
}

impl<R> Clone for Unbatched<R> {
    fn clone(&self) -> Self {
        Self { name: self.name, function: self.function.clone() }
    }
}

/// Calls the resolver of a subscription field, which gives a stream of events.
pub(crate) struct Subscribing<R> {
    /// The path of the function.
    pub name: &'static str,
    pub function: Arc<R>,
}
impl<F: SubscriptionField, R, O> FieldInvoker<F> for Subscribing<R>
where
    R: Fn(SubscriptionContext<F>) -> O + Send + Sync + 'static,
    O: Future<Output = SubscriptionResult<F>> + Send,
{
    const IS_BATCHING: bool = false;

    fn resolver_name(&self) -> &'static str {
        self.name
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<FieldResults, Throwable> {
        let selector = single(selectors)?;
        let result = self.subscribe(executor, selector, context).await;
        Ok(FieldResults::from_iter([(selector.clone(), result)]))
    }
}

impl<R> Subscribing<R> {
    /// Calls the resolver, and gives its stream of events for the engine.
    async fn subscribe<F: SubscriptionField, O>(
        &self,
        executor: &FieldExecutor<F, Self>,
        selector: &FieldSelector,
        engine: &Arc<dyn EngineExecutionContext>,
    ) -> Result<EngineValue, Throwable>
    where
        R: Fn(SubscriptionContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = SubscriptionResult<F>> + Send,
    {
        let context = ResolverContext::new(engine.clone(), executor.fragments.clone());
        let context = SubscriptionContext::<F>::new(context, selector)?;
        let events = handle_module_errors_async(self.name, async { (self.function)(context.clone()).await }).await?;
        context.stream_runs();

        let name = self.name;
        let values = stream::try_unfold((events, context), move |(mut events, context)| async move {
            let value = next_event::<F>(name, &mut events, &context).await?;
            Ok(value.map(|value| (value, (events, context))))
        });
        Ok(EventSource::value(values.boxed()))
    }
}

/// Waits for the next event of a subscription, and gives its value for the engine. `None` if the stream has ended.
async fn next_event<F: SubscriptionField>(
    resolver_name: &str,
    events: &mut BoxStream<'static, FieldResult<F>>,
    context: &SubscriptionContext<F>,
) -> Result<Option<EngineValue>, Throwable> {
    // The stream is code of the module too, and it can panic.
    let next = handle_module_errors_async(resolver_name, async { events.next().await.transpose() }).await?;
    let Some(event) = next else { return Ok(None) };
    Ok(Some(event.to_engine(context)?))
}

impl<R> Clone for Subscribing<R> {
    fn clone(&self) -> Self {
        Self { name: self.name, function: self.function.clone() }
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
pub(crate) struct Batched<R> {
    /// The path of the function.
    pub name: &'static str,
    pub function: Arc<R>,
}
impl<F: BatchedField, R, O> FieldInvoker<F> for Batched<R>
where
    R: Fn(BatchFieldContext<F>) -> O + Send + Sync + 'static,
    O: Future<Output = BatchFieldResult<F>> + Send,
{
    const IS_BATCHING: bool = true;

    fn resolver_name(&self) -> &'static str {
        self.name
    }
    async fn invoke(
        &self,
        executor: &FieldExecutor<F, Self>,
        selectors: &[Arc<FieldSelector>],
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<FieldResults, Throwable> {
        let mut contexts = Vec::with_capacity(selectors.len());
        for selector in selectors {
            let engine = invocation_context_for(context, &**selector)?;
            contexts.push(executor.context(&engine, selector)?);
        }
        let values = handle_module_errors_async(self.name, async { (self.function)(contexts.clone()).await }).await?;
        check_batch_size(&executor.id, selectors.len(), values.len())?;

        let mut results = FieldResults::default();
        for ((selector, context), value) in selectors.iter().zip(&contexts).zip(values) {
            let result = value.and_then(|value| value.to_engine(context));
            let result = result.map_err(|error| attributed_to_resolver(error, &executor.id));
            results.insert(selector.clone(), result);
        }
        Ok(results)
    }
}

impl<R> Clone for Batched<R> {
    fn clone(&self) -> Self {
        Self { name: self.name, function: self.function.clone() }
    }
}

/// Fails if a batch resolver did not return one value for each object that it was given.
fn check_batch_size(resolver: &str, given: usize, returned: usize) -> Result<(), Throwable> {
    if given == returned {
        return Ok(());
    }
    let message = format!(
        "The batchResolve function in the field resolver for {resolver} was given a batch of size {given} but \
         returned {returned} elements"
    );
    Err(ResolverException::new(UsageException::new(message, None).into(), resolver).into())
}

/// Wraps the failure of one item of a batch as a failure of the resolver, unless it is already classified or
/// carries the errors of a field.
pub(crate) fn attributed_to_resolver(error: Throwable, resolver: &str) -> Throwable {
    if error.is_attributed() || error.is::<ErroneousFieldException>() {
        error
    } else {
        ResolverException::new(error, resolver).into()
    }
}
