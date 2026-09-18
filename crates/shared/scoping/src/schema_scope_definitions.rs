// Ported from core/shared/scoping/src/main/kotlin/viaduct/scoping/SchemaScopeDefinitions.kt
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::schema_scoping::SchemaScoping;
use crate::schema_scoping_validator::{list, SchemaScopingValidationError, SchemaScopingValidator};
use crate::scoping_error_codes::ScopingErrorCodes;

type Errors = Vec<SchemaScopingValidationError>;

/// Decodes the definitions a build tool has already parsed out of `scopes.yaml`.
/// Rejecting a repeated mapping key belongs to the caller's parser, because the
/// duplicate is gone before a map exists.
pub struct SchemaScopeDefinitions;

struct DecodedEntry {
    id: String,
    scopes: Vec<String>,
}

impl SchemaScopeDefinitions {
    pub const SOURCE_FILE_NAME: &'static str = "scopes.yaml";
    pub const SUPPORTED_VERSION: &'static str = SchemaScoping::CURRENT_VERSION;

    /// `Err` carries every finding of the first stage that has any. An absent or empty
    /// document means "no scopes declared", which is not an error.
    pub fn from_decoded(decoded: Option<&Map<String, Value>>) -> Result<SchemaScoping, Errors> {
        let Some(decoded) = decoded.filter(|d| !d.is_empty()) else {
            return Ok(SchemaScoping::empty());
        };

        let mut errors = unknown_key_errors(
            decoded,
            ["schemaScopes", "scopedSchemas", "version"],
            "at the top level of scopes.yaml",
        );
        errors.extend(version_error(decoded));
        let universe = decode_universe(decoded, &mut errors);
        let entries = decode_entries(decoded, &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }

        errors.extend(universe_content_errors(universe.as_deref()));
        errors.extend(entry_content_errors(entries.as_deref().unwrap_or_default()));
        if !errors.is_empty() {
            return Err(errors);
        }

        let scoping = SchemaScoping::new(
            universe.unwrap_or_default().into_iter().collect(),
            entries
                .unwrap_or_default()
                .into_iter()
                .map(|e| (e.id, e.scopes.into_iter().collect()))
                .collect(),
        );
        let errors = SchemaScopingValidator::validate(&scoping);
        if errors.is_empty() {
            Ok(scoping)
        } else {
            Err(errors)
        }
    }
}

fn error(code: &'static str, message: impl Into<String>) -> SchemaScopingValidationError {
    SchemaScopingValidationError::new(code, message)
}

/// `None` when the key is absent. A key without a value is an empty list.
fn list_at<'a>(
    decoded: &'a Map<String, Value>,
    key: &str,
    expected: &str,
    errors: &mut Errors,
) -> Option<&'a [Value]> {
    match decoded.get(key)? {
        Value::Null => Some(&[]),
        Value::Array(items) => Some(items),
        other => {
            errors.push(wrong_type(key, expected, other));
            None
        }
    }
}

fn scope_ids(items: &[Value], path: &str, errors: &mut Errors) -> Vec<String> {
    let mut ids = Vec::new();
    for (i, item) in items.iter().enumerate() {
        ids.extend(scope_id_element(item, &format!("{path}[{i}]"), errors));
    }
    ids
}

fn decode_universe(decoded: &Map<String, Value>, errors: &mut Errors) -> Option<Vec<String>> {
    let items = list_at(decoded, "schemaScopes", "a list of scope IDs", errors)?;
    Some(scope_ids(items, "schemaScopes", errors))
}

fn decode_entries(decoded: &Map<String, Value>, errors: &mut Errors) -> Option<Vec<DecodedEntry>> {
    let items = list_at(decoded, "scopedSchemas", "a list of { id, scopes } entries", errors)?;
    let mut entries = Vec::new();
    for (i, item) in items.iter().enumerate() {
        entries.extend(decode_entry(item, &format!("scopedSchemas[{i}]"), errors));
    }
    Some(entries)
}

fn decode_entry(element: &Value, path: &str, errors: &mut Errors) -> Option<DecodedEntry> {
    let Value::Object(map) = element else {
        errors.push(wrong_type(path, "an object with an 'id' and a 'scopes' list", element));
        return None;
    };
    let before = errors.len();
    errors.extend(unknown_key_errors(map, ["id", "scopes"], &format!("in {path}")));

    let id = map.get("id").unwrap_or(&Value::Null);
    if !id.is_string() {
        errors.push(wrong_type(&format!("{path}.id"), "a scoped-schema ID", id));
    }
    let scopes = match map.get("scopes") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => scope_ids(items, &format!("{path}.scopes"), errors),
        Some(other) => {
            errors.push(wrong_type(&format!("{path}.scopes"), "a list of scope IDs", other));
            Vec::new()
        }
    };
    if errors.len() != before {
        return None;
    }
    Some(DecodedEntry { id: id.as_str()?.to_owned(), scopes })
}

fn scope_id_element(element: &Value, path: &str, errors: &mut Errors) -> Option<String> {
    let finding = match element {
        Value::String(s) => return Some(s.clone()),
        Value::Object(map) => match map.iter().next() {
            None => wrong_type(path, "a scope ID", element),
            Some((key, Value::Null)) => error(
                ScopingErrorCodes::SCOPES_FILE_WRONG_TYPE,
                format!(
                    "{path} decoded as an object rather than a scope ID. A trailing colon starts \
                     a YAML mapping: write '- {key}' without it."
                ),
            ),
            Some((key, value)) => error(
                ScopingErrorCodes::SCOPES_FILE_WRONG_TYPE,
                format!(
                    "{path} decoded as an object rather than a scope ID. A colon followed by a \
                     space starts a YAML mapping: write '- {key}:{}' with no space after the colon.",
                    text(value)
                ),
            ),
        },
        _ => wrong_type(path, "a scope ID", element),
    };
    errors.push(finding);
    None
}

fn universe_content_errors(universe: Option<&[String]>) -> Errors {
    let Some(universe) = universe else {
        return Vec::new();
    };
    if universe.is_empty() {
        return vec![error(
            ScopingErrorCodes::SCHEMA_SCOPES_EMPTY,
            "'schemaScopes' is declared but lists no scope IDs. Omit the key entirely if this \
             application defines no scopes; an empty list is not a way to say \"unscoped\".",
        )];
    }
    let mut errors = Errors::new();
    if let Some(duplicates) = duplicates(universe) {
        errors.push(error(
            ScopingErrorCodes::SCHEMA_SCOPE_DUPLICATE_ID,
            format!(
                "'schemaScopes' lists duplicate scope ID(s): {duplicates}. Each scope ID may only \
                 appear once."
            ),
        ));
    }
    errors.extend(universe.iter().filter_map(|id| SchemaScopingValidator::validate_scope_id(id)));
    errors
}

fn entry_content_errors(entries: &[DecodedEntry]) -> Errors {
    let mut errors = Errors::new();
    let ids: Vec<String> = entries.iter().map(|e| e.id.clone()).collect();
    if let Some(duplicates) = duplicates(&ids) {
        errors.push(error(
            ScopingErrorCodes::SCOPED_SCHEMA_DUPLICATE_ID,
            format!(
                "'scopedSchemas' declares duplicate 'id' value(s): {duplicates}. Each \
                 scoped-schema ID may only appear once."
            ),
        ));
    }
    for DecodedEntry { id, scopes } in entries {
        errors.extend(SchemaScopingValidator::validate_schema_id(id));
        if let Some(duplicates) = duplicates(scopes) {
            errors.push(error(
                ScopingErrorCodes::SCHEMA_SCOPE_DUPLICATE_ID,
                format!("Scoped schema '{id}' lists duplicate scope ID(s): {duplicates}."),
            ));
        }
        errors.extend(scopes.iter().filter_map(|s| SchemaScopingValidator::validate_scope_id(s)));
        if scopes.is_empty() {
            errors.push(error(
                ScopingErrorCodes::SCOPED_SCHEMA_EMPTY_SCOPES,
                format!(
                    "Scoped schema '{id}' selects no scopes. Every entry needs a non-empty \
                     'scopes' list; ask for the unscoped schema by its reserved id {} at runtime \
                     instead.",
                    SchemaScopingValidator::BASE_SCHEMA_ID
                ),
            ));
        }
    }
    errors
}

/// YAML decodes `version: 1` as a number and `version: "1"` as a string. Both count.
fn version_error(decoded: &Map<String, Value>) -> Option<SchemaScopingValidationError> {
    let supported = SchemaScopeDefinitions::SUPPORTED_VERSION;
    match decoded.get("version") {
        None | Some(Value::Null) => Some(error(
            ScopingErrorCodes::SCOPES_FILE_VERSION_MISSING,
            format!(
                "scopes.yaml is not empty but declares no 'version' value. Add 'version: \
                 {supported}' so a later release cannot read this file as a format it was not \
                 written for. An empty file needs no 'version'."
            ),
        )),
        Some(declared) if text(declared) == supported => None,
        Some(declared) => Some(error(
            ScopingErrorCodes::SCOPES_FILE_VERSION_UNSUPPORTED,
            format!(
                "scopes.yaml declares 'version: {}', which this version of Viaduct does not \
                 support. Supported: {supported}.",
                text(declared)
            ),
        )),
    }
}

/// `known` must be sorted, since the message lists it.
fn unknown_key_errors<const N: usize>(
    present: &Map<String, Value>,
    known: [&str; N],
    location: &str,
) -> Errors {
    let mut unknown: Vec<&String> = present.keys().filter(|k| !known.contains(&k.as_str())).collect();
    if unknown.is_empty() {
        return Vec::new();
    }
    unknown.sort();
    vec![error(
        ScopingErrorCodes::SCOPES_FILE_UNKNOWN_KEY,
        format!("Unknown key(s) {} {location}. Known keys: {}.", list(unknown), list(known)),
    )]
}

/// The sorted duplicated values, rendered as a list.
fn duplicates(values: &[String]) -> Option<String> {
    let mut counts = BTreeMap::new();
    for v in values {
        *counts.entry(v).or_insert(0) += 1;
    }
    counts.retain(|_, n| *n > 1);
    (!counts.is_empty()).then(|| list(counts.into_keys()))
}

fn wrong_type(path: &str, expected: &str, actual: &Value) -> SchemaScopingValidationError {
    let described = match actual {
        Value::Null => "empty".to_owned(),
        Value::Object(_) => "an object".to_owned(),
        Value::Array(_) => "a list".to_owned(),
        Value::Bool(b) => format!("boolean '{b}'"),
        Value::String(s) => format!("string '{s}'"),
        Value::Number(n) if n.is_f64() => format!("double '{n}'"),
        Value::Number(n) if n.as_i64().is_some_and(|i| i32::try_from(i).is_ok()) => {
            format!("int '{n}'")
        }
        Value::Number(n) => format!("long '{n}'"),
    };
    error(
        ScopingErrorCodes::SCOPES_FILE_WRONG_TYPE,
        format!("{path} must be {expected}, but was {described}."),
    )
}

/// Kotlin: `toString()` of a decoded value. Strings are not quoted.
fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => list(items.iter().map(text)),
        Value::Object(map) => {
            let pairs: Vec<String> = map.iter().map(|(k, v)| format!("{k}={}", text(v))).collect();
            format!("{{{}}}", pairs.join(", "))
        }
        other => other.to_string(),
    }
}
