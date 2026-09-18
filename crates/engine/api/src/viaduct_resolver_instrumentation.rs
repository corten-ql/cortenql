// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/resolver/ViaductResolverInstrumentation.kt
use std::collections::{HashMap, HashSet};
use crate::coordinate::Coordinate;
use crate::resolver_metadata::ResolverMetadata;

// Kotlin line 7
pub trait ResolverFunction<T> {
    async fn resolve(&self) -> T;
}

// Kotlin line 14
pub trait FetchFunction<T> {
    async fn fetch(&self) -> T;
}

// Kotlin line 21
pub trait SyncFetchFunction<T> {
    fn fetch(&self) -> T;
}

// Kotlin line 28
pub trait ViaductResolverInstrumentation {
    fn on_batch_resolver_dispatch(&self, metadata: ResolverMetadata, batch_size: i32, state: Option<InstrumentationState>) {

    }
    fn on_batch_resolver_invocation(&self, metadata: ResolverMetadata, batch_size: i32, state: Option<InstrumentationState>) {

    }
    fn create_instrumentation_state(&self, parameters: CreateInstrumentationStateParameters) -> InstrumentationState { DEFAULT_INSTRUMENTATION_STATE }
    fn instrument_resolver_execution<T>(&self, resolver: ResolverFunction<T>, parameters: InstrumentExecuteResolverParameters, state: Option<InstrumentationState>) -> ResolverFunction<T> { resolver }
    fn begin_fetch_selection(&self, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> FetchSelectionInstrumentation { FetchSelectionInstrumentation::noop }
    fn instrument_read_selection<T>(&self, fetch_fn: SyncFetchFunction<T>, parameters: InstrumentFetchSelectionParameters, state: Option<InstrumentationState>) -> SyncFetchFunction<T> { fetch_fn }
}

pub trait ViaductResolverInstrumentation_InstrumentationState {

}

pub struct ViaductResolverInstrumentation_Companion {
    pub default_instrumentation_state: Inferred,
    pub default: Inferred,
}

impl ViaductResolverInstrumentation_Companion {
    pub fn new() -> Self {
        Self { default_instrumentation_state: todo!("translate ObjectLiteralExpression at Kotlin line 56"), default: todo!("translate ObjectLiteralExpression at Kotlin line 59") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductResolverInstrumentation_CreateInstrumentationStateParameters {
    pub placeholder: bool,
}

impl ViaductResolverInstrumentation_CreateInstrumentationStateParameters {
    pub fn new(placeholder: bool) -> Self {
        Self { placeholder }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductResolverInstrumentation_InstrumentExecuteResolverParameters {
    pub resolver_metadata: ResolverMetadata,
    pub field_coordinate: Option<Coordinate>,
    pub execution_path: Option<ResultPath>,
}

impl ViaductResolverInstrumentation_InstrumentExecuteResolverParameters {
    pub fn new(resolver_metadata: ResolverMetadata, field_coordinate: Option<Coordinate>, execution_path: Option<ResultPath>) -> Self {
        Self { resolver_metadata, field_coordinate, execution_path }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductResolverInstrumentation_InstrumentFetchSelectionParameters {
    pub selection: String,
    pub parent_type_name: Option<String>,
    pub result_path: Option<ResultPath>,
}

impl ViaductResolverInstrumentation_InstrumentFetchSelectionParameters {
    pub fn new(selection: String, parent_type_name: Option<String>, result_path: Option<ResultPath>) -> Self {
        Self { selection, parent_type_name, result_path }
    }
}

pub trait ViaductResolverInstrumentation_FetchSelectionInstrumentation {
    fn finish(&self, cause: Option<KotlinError>);
}

pub struct ViaductResolverInstrumentation_FetchSelectionInstrumentation_Companion {
    pub noop: Inferred,
}

impl ViaductResolverInstrumentation_FetchSelectionInstrumentation_Companion {
    pub fn new() -> Self {
        Self { noop: todo!("translate CallExpression at Kotlin line 104") }
    }
}
