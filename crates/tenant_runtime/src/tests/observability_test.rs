// Ported from BatchResolverMetricsTest.kt, FieldBatchResolverExecutorImplTest.kt and BatchResolverExecutorTest.kt
use cortenql_engine::api::error_reporter::Metadata;
use cortenql_engine::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, InstrumentExecuteResolverParameters, InstrumentationState, ResolverFunction,
};
use cortenql_engine::api::resolver_metadata::ResolverMetadata;
use cortenql_engine::runtime::mat::MatSettings;
use cortenql_errors::exceptions::{
    ErroneousFieldException, FrameworkException, TenantResolverException, TenantUsageException,
};
use cortenql_tenant_api::context::Context;

use super::starwars::*;
use super::*;

/// Records the sizes of batches, and the errors of resolvers.
#[derive(Default)]
struct Recorder {
    batches: Log<String>,
    errors: Log<Throwable>,
}
struct SomeState;
impl InstrumentationState for SomeState {}
impl Recorder {
    fn add(
        &self,
        event: &str,
        metadata: &ResolverMetadata,
        size: usize,
        state: Option<&Arc<dyn InstrumentationState>>,
    ) {
        let state: &dyn std::any::Any = &**state.unwrap();
        assert!(state.is::<SomeState>());
        self.batches.add(format!("{event} {:?} {size}", metadata.resolver_type));
    }
}
impl CortenQLResolverInstrumentation for Recorder {
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        Arc::new(SomeState)
    }
    fn on_batch_resolver_dispatch(
        &self,
        metadata: &ResolverMetadata,
        size: usize,
        state: Option<&Arc<dyn InstrumentationState>>,
    ) {
        self.add("dispatch", metadata, size, state);
    }
    fn on_batch_resolver_invocation(
        &self,
        metadata: &ResolverMetadata,
        size: usize,
        state: Option<&Arc<dyn InstrumentationState>>,
    ) {
        self.add("invocation", metadata, size, state);
    }
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        _: &'a InstrumentExecuteResolverParameters,
        _: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> ResolverFunction<'a> {
        Box::new(move || {
            let resolve = async move { resolver().await.inspect_err(|error| self.errors.add(error.clone())) };
            Box::pin(resolve)
        })
    }
}

struct Observed {
    /// The resolvers of each error, whether the framework is at fault, and the error.
    reports: Vec<String>,
    batches: Vec<String>,
    /// As the resolvers gave them, before the engine adds where they occurred.
    errors: Vec<Throwable>,
}
async fn observe(module: TenantModule, query: &str) -> Observed {
    let reports = Log::default();
    let seen = reports.clone();
    let reporter = move |error: &Throwable, _: &str, metadata: &Metadata| {
        let resolvers = metadata.resolvers.clone().unwrap_or_default().join(" > ");
        seen.add(format!("[{resolvers}] {:?} {}", metadata.is_framework_error, &**error));
    };
    let recorder = Recorder::default();
    let (batches, errors) = (recorder.batches.clone(), recorder.errors.clone());
    let builder = builder([module]).unwrap().with_resolver_error_reporter(Arc::new(reporter));
    let service = builder.with_resolver_instrumentation(Arc::new(recorder)).build().await.unwrap();
    service.execute(ExecutionInput::new(query), &SchemaId::Base).await.unwrap();
    Observed { reports: reports.take(), batches: batches.take(), errors: errors.take() }
}

fn film(context: &Context) -> Result<SearchResult> {
    Ok(Film::builder(context).title("A").build()?.into())
}
/// As many films as the limit says. Their ratings are resolved together.
fn with_ratings<O>(rate: impl Fn(Vec<FieldContext<film::Rating>>) -> O + Send + Sync + 'static) -> TenantModule
where
    O: Future<Output = Result<Vec<Result<Option<f64>>>>> + Send + 'static,
{
    let films =
        |ctx: FieldContext<query::Search>| async move { (0..ctx.arguments().limit()?).map(|_| film(&ctx)).collect() };
    module().field::<query::Search, _>(films).batch_field::<film::Rating, _>(Requirements::default, rate)
}
fn search(limit: i32) -> String {
    format!("{{ search(filter: {{}}, limit: {limit}) {{ ... on Film {{ rating }} }} }}")
}
fn node(type_name: &str, id: &str, selections: &str) -> String {
    format!("node(id: \"{}\") {{ ... on {type_name} {{ {selections} }} }}", global_id(type_name, id))
}

#[tokio::test]
async fn field_batches_are_counted() {
    let rate = |contexts: Vec<_>| async move { Ok(contexts.iter().map(|_| Ok(Some(1.0))).collect()) };
    assert_eq!(["dispatch Field 3", "invocation Field 3"], observe(with_ratings(rate), &search(3)).await.batches[..]);
    assert_eq!(["dispatch Field 1", "invocation Field 1"], observe(with_ratings(rate), &search(1)).await.batches[..]);
    let failing = with_ratings(|_| async { Err(failure("no ratings")) });
    assert_eq!(["dispatch Field 2", "invocation Field 2"], observe(failing, &search(2)).await.batches[..]);
}

/// Equal IDs with different selections are in separate calls.
#[tokio::test]
async fn node_batches_are_counted_for_each_call() {
    let calls = Log::default();
    let seen = calls.clone();
    let module = module().batch_node::<Human, _>(move |contexts| {
        seen.add(contexts.iter().map(|ctx| ctx.id().internal_id()).collect::<String>());
        async move { Ok(contexts.into_iter().map(|ctx| (ctx, Err(failure("unknown")))).collect()) }
    });
    let [a, b, again] = [("a", "name"), ("b", "name"), ("a", "homeworld")].map(|(id, it)| node("Human", id, it));
    let observed = observe(module, &format!("{{ a: {a} b: {b} again: {again} }}")).await;
    assert_eq!(["dispatch Node 3", "invocation Node 2", "invocation Node 1"], observed.batches[..]);
    assert_eq!(["[Human] Some(false) unknown"; 3], observed.reports[..]);
    assert_eq!(["ab", "a"], calls.take()[..]);
}

#[tokio::test]
async fn resolvers_without_batches_are_not_counted() {
    let module = module().node::<Film, _>(|ctx| async move { ctx.node_ref(ctx.id()) });
    let observed = observe(module, &format!("{{ {} }}", node("Film", "1", "title"))).await;
    assert!(observed.batches.is_empty());
    assert_eq!(1, observed.reports.len());
    let expected = "[Film] Some(false) NodeReference returned from node resolver.";
    assert!(observed.reports[0].starts_with(expected), "{:?}", observed.reports);
}

/// What becomes of an error that is the result for one item of a batch.
async fn error_of_item(error: impl Into<Throwable>) -> Throwable {
    let error: Throwable = error.into();
    let module = with_ratings(move |_| {
        let error = error.clone();
        async move { Ok(vec![Ok(None), Err(error)]) }
    });
    let mut errors = observe(module, &search(2)).await.errors;
    assert_eq!(1, errors.len());
    errors.remove(0)
}
#[tokio::test]
async fn errors_of_items_are_attributed_to_the_resolver() {
    for error in [failure("broken"), TenantUsageException::new("broken", None).into()] {
        let error = error_of_item(error).await;
        assert_eq!(["Film.rating"], error.downcast_ref::<TenantResolverException>().unwrap().resolvers()[..]);
        assert_eq!("broken", (**error.throwable_cause().unwrap()).to_string());
    }
}
#[tokio::test]
async fn errors_that_are_already_attributed_stay_as_they_are() {
    assert!(error_of_item(FrameworkException::new("broken", None)).await.is::<FrameworkException>());
    assert!(error_of_item(ErroneousFieldException::new(vec![])).await.is::<ErroneousFieldException>());
    let error = error_of_item(TenantResolverException::new(failure("broken"), "Other.field")).await;
    assert_eq!(["Other.field"], error.downcast_ref::<TenantResolverException>().unwrap().resolvers()[..]);
}

#[tokio::test]
async fn each_item_of_a_batch_has_its_own_caller() {
    let callers = Log::default();
    let seen = callers.clone();
    let module = with_ratings(move |contexts| {
        let caller = |ctx: &FieldContext<film::Rating>| ctx.caller().unwrap().field_name.clone().unwrap();
        seen.add(contexts.iter().map(caller).collect::<Vec<_>>());
        async move { Ok(contexts.iter().map(|_| Ok(None)).collect()) }
    });
    let module = module
        .field::<query::Heroes, _>(|_| async { Ok(vec![]) })
        .field::<query::Film, _>(|ctx| async move { Film::builder(&ctx).title("B").build().map(Some) });
    let film = format!("film(id: \"{}\") {{ rating }}", global_id("Film", "1"));
    let search = search(1);
    let query = format!("{} {film} }}", search.strip_suffix('}').unwrap());
    observe(module, &query).await;
    assert_eq!([vec!["search".to_owned(), "film".into()]], callers.take()[..]);
}

#[tokio::test]
async fn selective_fields_are_resolved_again_for_other_selections_if_enabled() {
    for (is_enabled, expected) in [(false, 1), (true, 2)] {
        let calls = Log::default();
        let seen = calls.clone();
        let module = module()
            .field::<query::Search, _>(|ctx| async move { Ok(vec![film(&ctx)?]) })
            .field_with::<film::Summary, _>(
                || Requirements::object("characters { id }"),
                |ctx| async move { Ok(ctx.object_value().await?.characters()?.map(|it| it.len().to_string())) },
            )
            .field::<film::Characters, _>(move |ctx| {
                seen.add(ctx.selections().contains(character::Name).unwrap());
                async move { Ok(Some(vec![Droid::builder(&ctx).name("R2").build()?.into()])) }
            });
        let settings = MatSettings { is_enabled, ..MatSettings::default() };
        let service = builder([module]).unwrap().with_mat_settings(settings).build().await.unwrap();
        let query = "{ search(filter: {}) { ... on Film { summary characters { name } } } }";
        service.execute(ExecutionInput::new(query), &SchemaId::Base).await.unwrap();
        assert_eq!(expected, calls.take().len(), "{is_enabled}");
    }
}
