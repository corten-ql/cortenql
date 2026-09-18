// Ported from core/shared/scoping/src/main/kotlin/viaduct/scoping/SchemaScopingValidator.kt
use crate::schema_scoping::SchemaScoping;
use crate::scoping_error_codes::ScopingErrorCodes;

/// One validation finding. Build tools render it as `[code] message`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaScopingValidationError {
    pub code: &'static str,
    pub message: String,
}

impl SchemaScopingValidationError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

/// Kotlin: `List<String>.toString()`.
pub(crate) fn list<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> String {
    let items: Vec<String> = items.into_iter().map(|s| s.as_ref().to_owned()).collect();
    format!("[{}]", items.join(", "))
}

/// Pure validation rules shared by build-time and runtime consumers.
pub struct SchemaScopingValidator;

impl SchemaScopingValidator {
    /// Shape of a scope name in `@scope(to: [...])`. The segment after the colon may
    /// start with an underscore, as in `viaduct:__generated-types`.
    pub const SCOPE_ID_PATTERN: &'static str = "^[A-Za-z][A-Za-z0-9_-]*(:[A-Za-z0-9_-]+)?$";
    pub const SCHEMA_ID_PATTERN: &'static str = "^[A-Za-z][A-Za-z0-9_]*$";
    /// Reserved id of the unscoped schema, requested at runtime rather than declared.
    pub const BASE_SCHEMA_ID: &'static str = "BASE";
    pub const RESERVED_SCHEMA_IDS: [&'static str; 2] = [Self::BASE_SCHEMA_ID, "NONE"];
    const PRIVATE_SCOPE_SUFFIX: &'static str = ":private";

    /// Rejects the `*` wildcard too, which is only meaningful in SDL.
    pub fn validate_scope_id(id: &str) -> Option<SchemaScopingValidationError> {
        let word = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b));
        let (head, tail) = match id.split_once(':') {
            Some((head, tail)) => (head, Some(tail)),
            None => (id, None),
        };
        let valid = head.starts_with(|c: char| c.is_ascii_alphabetic())
            && word(head)
            && tail.is_none_or(|t| !t.is_empty() && word(t));
        if valid {
            return None;
        }
        Some(SchemaScopingValidationError::new(
            ScopingErrorCodes::SCOPE_ID_FORMAT_INVALID,
            format!(
                "Scope id '{id}' does not match required pattern {}. Scope ids appear in \
                 @scope(to: [...]): letters, digits, underscores and hyphens, starting with a \
                 letter, optionally with one ':'-separated namespace segment. Examples: \
                 viaduct:public, listing-block:private.",
                Self::SCOPE_ID_PATTERN
            ),
        ))
    }

    /// Reserved IDs are checked first so the user gets the more specific message.
    pub fn validate_schema_id(id: &str) -> Option<SchemaScopingValidationError> {
        if Self::RESERVED_SCHEMA_IDS.contains(&id) {
            return Some(SchemaScopingValidationError::new(
                ScopingErrorCodes::SCHEMA_ID_RESERVED,
                format!(
                    "Scoped-schema id '{id}' is reserved by Viaduct and cannot be declared. \
                     Reserved ids: {}.",
                    list(Self::RESERVED_SCHEMA_IDS)
                ),
            ));
        }
        let valid = id.starts_with(|c: char| c.is_ascii_alphabetic())
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if valid {
            return None;
        }
        Some(SchemaScopingValidationError::new(
            ScopingErrorCodes::SCHEMA_ID_FORMAT_INVALID,
            format!(
                "Scoped-schema id '{id}' does not match required pattern {}. Examples: \
                 PUBLIC_API, publicApi, FullApi.",
                Self::SCHEMA_ID_PATTERN
            ),
        ))
    }

    /// Cross-property violations only. An empty scope set passes here and is rejected
    /// by `SchemaScopeDefinitions`.
    pub fn validate(scoping: &SchemaScoping) -> Vec<SchemaScopingValidationError> {
        if !scoping.is_scoped() {
            if scoping.scoped_schemas.is_empty() {
                return Vec::new();
            }
            return vec![SchemaScopingValidationError::new(
                ScopingErrorCodes::SCOPED_SCHEMAS_WITHOUT_UNIVERSE,
                format!(
                    "{} scopedSchemas entry/entries are declared but schemaScopes is omitted. \
                     Declare the scope universe under schemaScopes, or remove the scopedSchemas \
                     entries entirely.",
                    scoping.scoped_schemas.len()
                ),
            )];
        }
        let mut errors = Vec::new();
        for (id, scopes) in &scoping.scoped_schemas {
            let unknown: Vec<&String> = scopes.difference(&scoping.scope_universe).collect();
            if unknown.is_empty() {
                continue;
            }
            // SDL grants "ns:private" to a type scoped to "ns". schemaScopes does not expand.
            let hint = if unknown.iter().any(|s| s.ends_with(Self::PRIVATE_SCOPE_SUFFIX)) {
                format!(
                    " A '{}' scope must be declared under schemaScopes in its own right, even \
                     though @scope(to: [...]) in SDL grants it implicitly.",
                    Self::PRIVATE_SCOPE_SUFFIX
                )
            } else {
                String::new()
            };
            errors.push(SchemaScopingValidationError::new(
                ScopingErrorCodes::SCOPED_SCHEMA_UNKNOWN_SCOPE,
                format!(
                    "Scoped schema '{id}' references scope id(s) not declared under schemaScopes: \
                     {}. Declared scopes: {}.{hint}",
                    list(unknown),
                    list(&scoping.scope_universe)
                ),
            ));
        }
        errors
    }
}
