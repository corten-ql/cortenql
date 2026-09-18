// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/getEscapedFieldName.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub fn to_escape() -> Inferred { set_of("as".to_owned(), "break".to_owned(), "class".to_owned(), "continue".to_owned(), "do".to_owned(), "else".to_owned(), "false".to_owned(), "for".to_owned(), "fun".to_owned(), "if".to_owned(), "in".to_owned(), "interface".to_owned(), "is".to_owned(), "null".to_owned(), "object".to_owned(), "package".to_owned(), "return".to_owned(), "super".to_owned(), "this".to_owned(), "throw".to_owned(), "true".to_owned(), "try".to_owned(), "typealias".to_owned(), "typeof".to_owned(), "val".to_owned(), "var".to_owned(), "when".to_owned(), "while".to_owned()) + set_of("_".to_owned(), "__".to_owned(), "___".to_owned()) }

// Kotlin line 40
pub fn get_escaped_field_name(name: String, suffix: String) -> String { if TO_ESCAPE::contains(name) {
    format!("`{}{}`", name, suffix);
} else {
    name + suffix;
} }
