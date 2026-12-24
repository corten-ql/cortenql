//! Names of the schema as Rust names.
use std::collections::HashSet;

/// Besides keywords, this has the names of the functions that all generated types have. `_` is a name in GraphQL, and
/// that of the field that a query type without fields gets, but not in Rust.
const RESERVED: [&str; 59] = [
    "_",
    "abstract",
    "as",
    "async",
    "await",
    "base",
    "become",
    "box",
    "break",
    "build",
    "builder",
    "clone",
    "const",
    "continue",
    "crate",
    "do",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "override",
    "priv",
    "pub",
    "put",
    "ref",
    "return",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "to_builder",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
];

/// Gives each name once, adding an underscore if it is taken or reserved.
#[derive(Default)]
pub struct Scope(HashSet<String>);
impl Scope {
    /// Reserves `name`, or the first free variant of it, and gives what was reserved.
    pub fn add(&mut self, mut name: String) -> String {
        while RESERVED.contains(&&*name) || self.0.contains(&name) {
            name.push('_');
        }
        self.0.insert(name.clone());
        name
    }
}

/// `filmCount` and `film_count` become `FilmCount`.
pub fn pascal_case(name: &str) -> String {
    let capitalized = name.split('_').filter(|part| !part.is_empty()).map(|part| {
        let (first, rest) = part.split_at(1);
        first.to_uppercase() + rest
    });
    starting_with_letter(capitalized.collect())
}

/// `NEW_HOPE` becomes `NewHope`.
pub fn enum_value_name(name: &str) -> String {
    if name.contains(|c: char| c.is_ascii_lowercase()) {
        pascal_case(name)
    } else {
        pascal_case(&name.to_ascii_lowercase())
    }
}

/// `filmCount` becomes `film_count` and `htmlURL` becomes `html_url`.
pub fn snake_case(name: &str) -> String {
    let chars: Vec<_> = name.trim_matches('_').chars().collect();
    let mut result = String::new();
    for (i, c) in chars.iter().enumerate() {
        let starts_word = i > 0
            && c.is_ascii_uppercase()
            && chars[i - 1] != '_'
            && (!chars[i - 1].is_ascii_uppercase() || chars.get(i + 1).is_some_and(char::is_ascii_lowercase));
        if starts_word {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase());
    }
    starting_with_letter(result)
}

/// Rust names cannot start with a digit or an underscore alone, so those get an underscore in front.
fn starting_with_letter(name: String) -> String {
    if name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        name
    } else {
        format!("_{name}")
    }
}
