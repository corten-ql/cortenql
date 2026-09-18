// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverProcessorLoggerExtensions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub fn logging_resolver_processor(receiver: KSPLogger, message: String, args: Option<KotlinAny>) {
    logging(todo!("translate StringTemplateExpression at Kotlin line 17"));
}

// Kotlin line 20
pub fn error_resolver_processor(receiver: KSPLogger, message: String, args: Option<KotlinAny>) {
    error(todo!("translate StringTemplateExpression at Kotlin line 24"));
}

// Kotlin line 27
pub fn error_resolver_processor(receiver: KSPLogger, message: String, symbol: KSNode) {
    error(format!("[ResolverSelectionSetProcessor] {}", message), symbol);
}
