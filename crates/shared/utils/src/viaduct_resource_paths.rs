// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/resources/ViaductResourcePaths.kt
use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;
use vd_shared_errors::throwable::IllegalArgumentException;

type Checked<T> = Result<T, IllegalArgumentException>;

fn require(condition: bool, message: impl FnOnce() -> String) -> Checked<()> {
    if condition {
        Ok(())
    } else {
        Err(IllegalArgumentException::new(message()))
    }
}

/// Canonical resource paths: `viaduct/<artifact>/<owner>/<origin>/<relative file>`.
pub struct ViaductResourcePaths;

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

fn require_component(value: &str) -> Checked<()> {
    let portable = !value.is_empty()
        && value != "."
        && value != ".."
        && !value.ends_with('.')
        && !value.ends_with(' ')
        && !value.chars().any(|c| c.is_control() || "<>:\"\\|?*".contains(c))
        && !is_reserved(value);
    require(portable, || format!("Non-portable Viaduct resource path component '{value}'"))
}

impl ViaductResourcePaths {
    pub const FRAMEWORK: &'static str = "viaduct.core";
    // Stable producer keys, so execution manifest paths survive plugin renames.
    pub const KOTLIN_GENERATOR: &'static str = "com.airbnb.viaduct.module-gradle-plugin";
    pub const JAVA_GENERATOR: &'static str = "com.airbnb.viaduct.module-java-gradle-plugin";
    pub const MANIFEST_ROOT: &'static str = "viaduct/execution-manifest";

    pub fn require_id(value: &str) -> Checked<()> {
        let valid = value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && value.bytes().any(|b| b.is_ascii_alphanumeric());
        require(valid, || format!("Invalid Viaduct resource identity '{value}'"))?;
        require_component(value)
    }

    pub fn validate(path: &str) -> Checked<String> {
        let parts: Vec<&str> = path.split('/').collect();
        parts.iter().try_for_each(|p| require_component(p))?;
        let part = |i: usize| parts.get(i).copied().unwrap_or_default();
        require(part(0) == "viaduct" && ARTIFACTS.contains(&part(1)), || {
            format!("Invalid canonical Viaduct resource path '{path}'")
        })?;
        let origin = match part(2) {
            "application" => 3,
            "module" | "plugin" => {
                Self::require_id(part(3))?;
                4
            }
            _ => {
                return Err(IllegalArgumentException::new(format!(
                    "Invalid Viaduct resource owner in '{path}'"
                )))
            }
        };
        let relative = match part(origin) {
            "source" => origin + 1,
            "generated" => {
                Self::require_id(part(origin + 1))?;
                origin + 2
            }
            _ => {
                return Err(IllegalArgumentException::new(format!(
                    "Invalid Viaduct resource origin in '{path}'"
                )))
            }
        };
        require(parts.len() > relative, || format!("Missing relative filename in '{path}'"))?;
        Ok(path.to_owned())
    }

    /// A key under which paths that collide on some file system are equal.
    pub fn normalized(path: &str) -> Checked<String> {
        Ok(Self::validate(path)?.nfc().collect::<String>().to_lowercase())
    }

    pub fn at_stage(path: &str, stage: &str) -> Checked<String> {
        Self::validate(path)?;
        let rest: Vec<&str> = path.split('/').skip(2).collect();
        Self::validate(&format!("viaduct/{stage}/{}", rest.join("/")))
    }

    pub fn archive(path: &str) -> Checked<String> {
        Ok(format!("META-INF/{}", Self::validate(path)?))
    }

    pub fn from_archive(path: &str) -> Checked<String> {
        match path.strip_prefix("META-INF/") {
            Some(rest) => Self::validate(rest),
            None => Err(IllegalArgumentException::new(format!(
                "Missing archive prefix in '{path}'"
            ))),
        }
    }

    pub fn manifest_package(path: &str) -> Checked<String> {
        Self::validate(path)?;
        let file = path
            .strip_prefix(Self::MANIFEST_ROOT)
            .filter(|rest| rest.starts_with('/'))
            .and_then(|rest| rest.strip_suffix(".json"))
            .and_then(|rest| rest.rsplit('/').next());
        file.map(str::to_owned).ok_or_else(|| {
            IllegalArgumentException::new(format!("Invalid execution manifest path '{path}'"))
        })
    }

    /// Whether the package is `prefix` or nested below it. No prefix matches everything.
    pub fn matches_package(package_name: &str, prefix: Option<&str>) -> bool {
        prefix.is_none_or(|prefix| {
            package_name.strip_prefix(prefix).is_some_and(|r| r.is_empty() || r.starts_with('.'))
        })
    }

    pub fn manifest(module_id: &str, generator: &str, filename: &str) -> Checked<String> {
        Self::require_id(module_id)?;
        Self::require_id(generator)?;
        let root = Self::MANIFEST_ROOT;
        Self::validate(&format!("{root}/module/{module_id}/generated/{generator}/{filename}"))
    }
}

/// Detects two contributors producing the same path.
#[derive(Debug, Default)]
pub struct ViaductResourceClaims {
    claims: HashMap<String, (String, String)>,
}

impl ViaductResourceClaims {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.claims.clear();
    }

    pub fn claim(&mut self, path: &str, contributor: &str) -> Checked<()> {
        let key = ViaductResourcePaths::normalized(path)?;
        if let Some((other_path, other)) = self.claims.get(&key) {
            return Err(IllegalArgumentException::new(format!(
                "Conflicting Viaduct resource '{path}' from '{contributor}' and '{other_path}' \
                 from '{other}'"
            )));
        }
        self.claims.insert(key, (path.to_owned(), contributor.to_owned()));
        Ok(())
    }
}

/// Upstream covers this file from other modules, so these cases follow the source's branches.
#[cfg(test)]
mod tests {
    use super::{ViaductResourceClaims, ViaductResourcePaths as P};

    #[test]
    fn validates_owner_origin_and_filename() {
        for ok in [
            "viaduct/schema/application/source/a.graphqls",
            "viaduct/schema/module/data.todo/source/dir/a.graphqls",
            "viaduct/resource-index/application/generated/viaduct.core/schema-v1.index",
            "viaduct/schema/plugin/dev.example/generated/gen/a.graphqls",
        ] {
            assert_eq!(ok, P::validate(ok).unwrap());
            assert_eq!(ok, P::from_archive(&P::archive(ok).unwrap()).unwrap());
        }
        for (bad, expected) in [
            ("other/schema/application/source/a", "Invalid canonical"),
            ("viaduct/unknown/application/source/a", "Invalid canonical"),
            ("viaduct", "Invalid canonical"),
            ("viaduct/schema/team/source/a", "resource owner"),
            ("viaduct/schema/application/made/a", "resource origin"),
            ("viaduct/schema/application/source", "Missing relative filename"),
            ("viaduct/schema/module", "resource identity"),
            ("viaduct/schema/application/source/../a", "Non-portable"),
            ("viaduct/schema/application/source//a", "Non-portable"),
        ] {
            let e = P::validate(bad).unwrap_err().to_string();
            assert!(e.contains(expected), "{bad}: {e}");
        }
    }

    #[test]
    fn rejects_components_that_some_file_system_cannot_store() {
        let path = |c: &str| format!("viaduct/schema/application/source/{c}");
        for bad in ["con", "NUL.txt", "com1", "LPT9.a.b", "com¹", "a.", "a ", "a:b", "a\u{7}", "a*"] {
            assert!(P::validate(&path(bad)).is_err(), "{bad:?}");
        }
        for ok in ["console", "com", "com0", "com10", "lpt", "a b", ".a", "é"] {
            assert!(P::validate(&path(ok)).is_ok(), "{ok:?}");
        }
    }

    #[test]
    fn manifests_and_stages() {
        let m = P::manifest("a.b", P::KOTLIN_GENERATOR, "com.example.json").unwrap();
        assert_eq!(
            "viaduct/execution-manifest/module/a.b/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.json",
            m
        );
        assert_eq!("com.example", P::manifest_package(&m).unwrap());
        assert!(P::manifest_package("viaduct/schema/application/source/a.json").is_err());
        assert_eq!(
            "viaduct/final-schema/application/source/a",
            P::at_stage("viaduct/schema/application/source/a", "final-schema").unwrap()
        );
        assert!(P::matches_package("a.b", None) && P::matches_package("a.b", Some("a")));
        assert!(P::matches_package("a", Some("a")) && !P::matches_package("ab", Some("a")));
    }

    #[test]
    fn claims_collide_across_case_and_unicode_form() {
        let mut claims = ViaductResourceClaims::new();
        claims.claim("viaduct/schema/application/source/\u{c9}.graphqls", "one").unwrap();
        let e = claims.claim("viaduct/schema/application/source/e\u{301}.graphqls", "two");
        let e = e.unwrap_err().to_string();
        assert!(e.contains("'one'") && e.contains("'two'"), "{e}");
        claims.clear();
        claims.claim("viaduct/schema/application/source/e\u{301}.graphqls", "two").unwrap();
    }
}
