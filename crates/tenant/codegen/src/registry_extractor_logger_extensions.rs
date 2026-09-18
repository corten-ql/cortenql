// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorLoggerExtensions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub fn logging_registry_extractor(receiver: KSPLogger, message: String, args: Option<KotlinAny>) {
    logging(todo!("translate StringTemplateExpression at Kotlin line 17"));
}

// Kotlin line 20
pub fn warn_registry_extractor(receiver: KSPLogger, message: String, args: Option<KotlinAny>) {
    warn(todo!("translate StringTemplateExpression at Kotlin line 24"));
}

// Kotlin line 27
pub fn error_registry_extractor(receiver: KSPLogger, message: String, args: Option<KotlinAny>) {
    error(todo!("translate StringTemplateExpression at Kotlin line 31"));
}

// Kotlin line 34
pub fn error_registry_extractor(receiver: KSPLogger, message: String, symbol: KSNode) {
    error(format!("[RegistryExtractor] {}", message), symbol);
}

// Kotlin line 41
fn format_slf4j(message: String, args: Option<KotlinAny>) -> String {
    if args.is_empty() {
        return message;
    };
    let builder = StringBuilder::new();
    let mut search_start = 0;
    let mut arg_index = 0;
    todo!("translate WhileExpression at Kotlin line 53");
    if arg_index < args.len() {
        builder.append(" [extra args: ".to_owned());
        builder.append(args.drop(arg_index).todo!("translate CallExpression at Kotlin line 72"));
        builder.append(']');
    };
    return builder.to_string();
}

// Kotlin line 79
fn render_arg(arg: Option<KotlinAny>) -> String {
    return todo!("translate WhenExpression at Kotlin line 80");
}
