// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/GraphQLJavaExtensions.kt
use std::collections::{HashMap, HashSet};
use crate::composite_local_context::CompositeLocalContext;
use crate::dispatcher_local_context::DispatcherLocalContext;

// Kotlin line 12
pub async fn execute_with_dispatcher<T>(receiver: ExecutionContext, block: Box<dyn Fn() -> T>) -> T {
    let dispatcher_local_context = self.execution_input.get_local_context_for_type().unwrap_or_else(|| return block());
    return todo!("translate CallExpression at Kotlin line 14");
}

// Kotlin line 19
pub fn as_composite_local_context() -> CompositeLocalContext { todo!("property initialization at Kotlin line 19") }

// Kotlin line 27
pub fn composite_local_context() -> CompositeLocalContext { todo!("property initialization at Kotlin line 27") }

// Kotlin line 30
pub fn composite_local_context() -> CompositeLocalContext { todo!("property initialization at Kotlin line 30") }

// Kotlin line 33
pub fn on_completed_nullable(receiver: Option<InstrumentationContext<KotlinAny>>, result: Option<KotlinAny>, throwable: Option<KotlinError>) {
    todo!("translate AnnotatedExpression at Kotlin line 44");
}
