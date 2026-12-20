//! Canonical names of schema files, which say where a file comes from. Ported from ViaductResourcePaths.kt.
use cortenql_errors::throwable::IllegalArgumentException;

/// A result whose error is an `IllegalArgumentException`.
type Checked<T> = Result<T, IllegalArgumentException>;

/// An error with the message of `message` unless `condition` holds.
fn require(condition: bool, message: impl FnOnce() -> String) -> Checked<()> {
    if condition {
        Ok(())
    } else {
        Err(IllegalArgumentException::new(message()))
    }
}

/// Canonical resource paths: `cortenql/<artifact>/<owner>/<origin>/<relative file>`.
pub(crate) struct CortenQLResourcePaths;

/// The kinds of artifact, which form the second component of a path.
const ARTIFACTS: [&str; 7] = [
    "schema",
    "central-schema",
    "final-schema",
    "final-schema-contribution",
    "execution-manifest",
    "resource-index",
    "schema-scoping-manifest",
];

/// Device names that Windows reserves, with or without an extension.
fn is_reserved(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component).to_ascii_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) {
        return true;
    }
    let numbered = stem.strip_prefix("COM").or_else(|| stem.strip_prefix("LPT"));
    let mut rest = numbered.unwrap_or_default().chars();
    matches!((rest.next(), rest.next()), (Some('1'..='9' | '¹' | '²' | '³'), None))
}

/// Checks that `value` can be a file or directory name on every platform.
fn require_component(value: &str) -> Checked<()> {
    let portable = !value.is_empty()
        && value != "."
        && value != ".."
        && !value.ends_with('.')
        && !value.ends_with(' ')
        && !value.chars().any(|c| c.is_control() || "<>:\"\\|?*".contains(c))
        && !is_reserved(value);
    require(portable, || format!("Non-portable CortenQL resource path component '{value}'"))
}

impl CortenQLResourcePaths {
    /// Checks that `value` can be the ID of a module or plugin: letters, digits, `.`, `_` and `-`, with at
    /// least one letter or digit.
    pub(crate) fn require_id(value: &str) -> Checked<()> {
        let valid = value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && value.bytes().any(|b| b.is_ascii_alphanumeric());
        require(valid, || format!("Invalid CortenQL resource identity '{value}'"))?;
        require_component(value)
    }

    /// Checks that `path` has the canonical form and returns it unchanged.
    ///
    /// The owner is `application`, `module/<id>` or `plugin/<id>`, and the origin `source` or
    /// `generated/<id>`. At least one component must follow as the relative file name.
    pub(crate) fn validate(path: &str) -> Checked<String> {
        let parts: Vec<&str> = path.split('/').collect();
        parts.iter().try_for_each(|p| require_component(p))?;
        let part = |i: usize| parts.get(i).copied().unwrap_or_default();
        require(part(0) == "cortenql" && ARTIFACTS.contains(&part(1)), || {
            format!("Invalid canonical CortenQL resource path '{path}'")
        })?;
        let origin = match part(2) {
            "application" => 3,
            "module" | "plugin" => {
                Self::require_id(part(3))?;
                4
            }
            _ => return Err(IllegalArgumentException::new(format!("Invalid CortenQL resource owner in '{path}'"))),
        };
        let relative = match part(origin) {
            "source" => origin + 1,
            "generated" => {
                Self::require_id(part(origin + 1))?;
                origin + 2
            }
            _ => return Err(IllegalArgumentException::new(format!("Invalid CortenQL resource origin in '{path}'"))),
        };
        require(parts.len() > relative, || format!("Missing relative filename in '{path}'"))?;
        Ok(path.to_owned())
    }
}

/// Upstream covers this file from other modules, so these cases follow the source's branches.
#[cfg(test)]
mod tests {
    use super::CortenQLResourcePaths as P;

    #[test]
    fn validates_owner_origin_and_filename() {
        for ok in [
            "cortenql/schema/application/source/a.graphqls",
            "cortenql/schema/module/data.todo/source/dir/a.graphqls",
            "cortenql/resource-index/application/generated/cortenql.core/schema-v1.index",
            "cortenql/schema/plugin/dev.example/generated/gen/a.graphqls",
        ] {
            assert_eq!(ok, P::validate(ok).unwrap());
        }
        for (bad, expected) in [
            ("other/schema/application/source/a", "Invalid canonical"),
            ("cortenql/unknown/application/source/a", "Invalid canonical"),
            ("cortenql", "Invalid canonical"),
            ("cortenql/schema/team/source/a", "resource owner"),
            ("cortenql/schema/application/made/a", "resource origin"),
            ("cortenql/schema/application/source", "Missing relative filename"),
            ("cortenql/schema/module", "resource identity"),
            ("cortenql/schema/application/source/../a", "Non-portable"),
            ("cortenql/schema/application/source//a", "Non-portable"),
        ] {
            let e = P::validate(bad).unwrap_err().to_string();
            assert!(e.contains(expected), "{bad}: {e}");
        }
    }

    #[test]
    fn rejects_components_that_some_file_system_cannot_store() {
        let path = |c: &str| format!("cortenql/schema/application/source/{c}");
        for bad in ["con", "NUL.txt", "com1", "LPT9.a.b", "com¹", "a.", "a ", "a:b", "a\u{7}", "a*"] {
            assert!(P::validate(&path(bad)).is_err(), "{bad:?}");
        }
        for ok in ["console", "com", "com0", "com10", "lpt", "a b", ".a", "é"] {
            assert!(P::validate(&path(ok)).is_ok(), "{ok:?}");
        }
    }
}
