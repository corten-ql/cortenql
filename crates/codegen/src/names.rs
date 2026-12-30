//! Names of the schema as Rust names.
use std::collections::HashSet;

/// Names that always get an underscore. Besides keywords, this has the names of the functions of generated types, also of
/// those that only some types have. A field with such a name would hide the function. `_` is a name in GraphQL, and that
/// of the field that a query type without fields gets, but not in Rust.
const KEYWORDS_AND_FUNCTIONS: [&str; 69] = [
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
    "from_edges",
    "from_list",
    "from_slice",
    "from_slice_at",
    "gen",
    "get",
    "get_alias",
    "if",
    "impl",
    "in",
    "is_present",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "object_builder",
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
    "try_get",
    "try_get_alias",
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

/// The Rust names that are taken in one place of the generated code. Each is given once: if a name is taken already, the
/// next one gets an underscore.
#[derive(Default)]
pub struct ReservedNames {
    names: HashSet<String>,
}
impl ReservedNames {
    /// Reserves `name`, or the first free variant of it, and gives what was reserved.
    pub fn reserve(&mut self, mut name: String) -> String {
        while KEYWORDS_AND_FUNCTIONS.contains(&&*name) || self.names.contains(&name) {
            name.push('_');
        }
        self.names.insert(name.clone());
        name
    }

    /// Reserves what `convert` makes of each name, and gives the results in the order of `names`.
    ///
    /// If several become the same, the one that is written like that already gets it, or else the first in the
    /// alphabet. Who gets it must not depend on the order in the schema: the code would still compile after two fields
    /// change places, and read the other one.
    pub fn reserve_all<'n>(
        &mut self,
        names: impl IntoIterator<Item = &'n str>,
        convert: impl Fn(&str) -> String,
    ) -> Vec<String> {
        let mut names: Vec<_> = names.into_iter().enumerate().collect();
        names.sort_by_key(|(_, name)| (convert(name) != **name, *name));
        let mut reserved: Vec<_> =
            names.into_iter().map(|(index, name)| (index, self.reserve(convert(name)))).collect();
        reserved.sort_by_key(|(index, _)| *index);
        reserved.into_iter().map(|(_, name)| name).collect()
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
