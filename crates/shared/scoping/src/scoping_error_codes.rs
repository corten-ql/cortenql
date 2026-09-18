// Ported from core/shared/scoping/src/main/kotlin/viaduct/scoping/ScopingErrorCodes.kt

/// Stable identifiers attached to every scope definition error. Downstream tooling
/// matches on them, so a published code must not be renamed.
pub struct ScopingErrorCodes;

macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        impl ScopingErrorCodes {
            $($(#[$doc])* pub const $name: &'static str = stringify!($name);)*
        }
    };
}
codes! {
    /// `scopes.yaml` could not be parsed, or repeated a mapping key.
    SCOPES_FILE_MALFORMED,
    /// An unrecognized key, at the top level or inside an entry.
    SCOPES_FILE_UNKNOWN_KEY,
    /// A value had the wrong shape or element type for its key.
    SCOPES_FILE_WRONG_TYPE,
    /// Definitions were declared without a `version`.
    SCOPES_FILE_VERSION_MISSING,
    /// The declared `version` is not supported.
    SCOPES_FILE_VERSION_UNSUPPORTED,
    /// A scope ID does not match the SDL identifier shape.
    SCOPE_ID_FORMAT_INVALID,
    /// A scoped-schema ID does not match the API-name identifier shape.
    SCHEMA_ID_FORMAT_INVALID,
    /// A scoped-schema ID is reserved by Viaduct.
    SCHEMA_ID_RESERVED,
    /// Scoped schemas were declared without a scope universe.
    SCOPED_SCHEMAS_WITHOUT_UNIVERSE,
    /// A scoped schema references scope IDs missing from the universe.
    SCOPED_SCHEMA_UNKNOWN_SCOPE,
    /// A scoped schema selected no scopes.
    SCOPED_SCHEMA_EMPTY_SCOPES,
    /// `schemaScopes` was declared but listed no scope IDs.
    SCHEMA_SCOPES_EMPTY,
    /// A list of scope IDs contained the same ID more than once.
    SCHEMA_SCOPE_DUPLICATE_ID,
    /// Two `scopedSchemas` entries declared the same `id`.
    SCOPED_SCHEMA_DUPLICATE_ID,
}
