//! Names of services and modules, which become names of crates, functions and GraphQL fields.
use crate::Result;

/// Names that Rust or Cargo refuses for a crate, or that mean another crate.
const RESERVED: &[&str] = &[
    "abstract",
    "alloc",
    "as",
    "async",
    "await",
    "become",
    "box",
    "break",
    "const",
    "continue",
    "core",
    "cortenql",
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
    "proc_macro",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "std",
    "struct",
    "super",
    "test",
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

/// Names of files that Windows does not allow, with any ending. Those with a digit come on top, such as `com1`.
const DEVICES: &[&str] = &["aux", "con", "nul", "prn"];

/// Names of folders that Cargo makes next to a program, so that no program can have them.
const BUILD_FOLDERS: &[&str] = &["build", "deps", "examples", "incremental"];

/// Refuses a name that cannot be the name of a crate.
pub fn check(name: &str) -> Result<()> {
    let valid = name.starts_with(|first: char| first.is_ascii_lowercase())
        && name.split(['-', '_']).all(|word| !word.is_empty())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        return Err(format!("`{name}` cannot be a name. Use lowercase letters, digits and dashes, as in my-app").into());
    }
    if RESERVED.contains(&in_code(name).as_str()) {
        return Err(format!("`{name}` cannot be a name, because it has a meaning in Rust or CortenQL").into());
    }
    let port = name.strip_prefix("com").or(name.strip_prefix("lpt"));
    if DEVICES.contains(&name) || port.is_some_and(|digit| matches!(digit.as_bytes(), [b'1'..=b'9'])) {
        return Err(format!("`{name}` cannot be a name, because Windows has no folders with it").into());
    }
    Ok(())
}

/// Refuses a name that cannot be the name of a service.
pub fn check_service(name: &str) -> Result<()> {
    check(name)?;
    if BUILD_FOLDERS.contains(&name) {
        return Err(format!("`{name}` cannot be the name of a service, because Cargo needs a folder with it").into());
    }
    if name == "greetings" {
        return Err("a new service has a module `greetings`, so it needs another name itself".into());
    }
    Ok(())
}

/// The name of the crate in Rust code: `user_accounts` for `user-accounts`.
pub fn in_code(name: &str) -> String {
    name.replace('-', "_")
}

/// The name of the type that stands for a field: `UserAccounts` for `user-accounts`.
pub fn marker(name: &str) -> String {
    let capitalized = |word: &str| word[..1].to_uppercase() + &word[1..];
    name.split(['-', '_']).map(capitalized).collect()
}

/// The name as a GraphQL field: `userAccounts` for `user-accounts`.
pub fn field(name: &str) -> String {
    let marker = marker(name);
    marker[..1].to_lowercase() + &marker[1..]
}
