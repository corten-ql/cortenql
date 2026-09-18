// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/DataLoaderExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_dataloader::internal_data_loader::BatchLoaderEnvironment;
use vd_shared_dataloader::data_loader::DataLoader;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 9
pub fn with_invocation_contexts(receiver: EngineExecutionContext, invocation_contexts: HashMap<KotlinAny, EngineExecutionContext>) -> EngineExecutionContext { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 10")).for_batch(invocation_contexts) }

// Kotlin line 12
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverInvocationContext {
    pub execution_context: EngineExecutionContext,
    pub instrumentation_context: Option<ResolverInstrumentationContext>,
}

impl ResolverInvocationContext {
    pub fn new(execution_context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Self {
        Self { execution_context, instrumentation_context }
    }
}

// Kotlin line 17
pub fn invocation_context_for_batch_load_from_keys<K, V, C>(receiver: DataLoader<K, V, C>, keys: HashSet<K>, environment: BatchLoaderEnvironment<K>) -> ResolverInvocationContext {
    let context = todo!("translate SafeQualifiedExpression at Kotlin line 21").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 23"));
    return if keys.len() <= 1 {
        context;
    } else {
        let invocation_contexts = keys.todo!("translate CallExpression at Kotlin line 28");
        context.copy((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 35")).for_batch(invocation_contexts));
    };
}
