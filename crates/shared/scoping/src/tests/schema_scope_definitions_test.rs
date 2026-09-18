// Ported from core/shared/scoping/src/test/kotlin/viaduct/scoping/SchemaScopeDefinitionsTest.kt
use serde_json::{json, Value};

use crate::schema_scope_definitions::SchemaScopeDefinitions;
use crate::schema_scoping::SchemaScoping;
use crate::tests::schema_scoping_test::scoping;
use crate::schema_scoping_validator::{SchemaScopingValidationError, SchemaScopingValidator};
use crate::scoping_error_codes::ScopingErrorCodes as Codes;

fn decode(v: Value) -> Result<SchemaScoping, Vec<SchemaScopingValidationError>> {
    SchemaScopeDefinitions::from_decoded(v.as_object())
}
#[track_caller]
fn fails_with(code: &str, v: Value) -> String {
    let errors = decode(v).expect_err("expected failure");
    let found = errors.iter().find(|e| e.code == code);
    found.unwrap_or_else(|| panic!("expected {code}, got {errors:?}")).message.clone()
}
fn codes(v: Value) -> Vec<&'static str> {
    decode(v).expect_err("expected failure").iter().map(|e| e.code).collect()
}

#[test]
fn absent_empty_and_version_only_documents_decode_to_no_scoping() {
    assert_eq!(Ok(SchemaScoping::empty()), SchemaScopeDefinitions::from_decoded(None));
    assert_eq!(Ok(SchemaScoping::empty()), decode(json!({})));
    assert_eq!(Ok(SchemaScoping::empty()), decode(json!({"version": 1})));
}

#[test]
fn a_universe_without_named_entries_is_valid() {
    let actual = decode(json!({"version": 1, "schemaScopes": ["public", "internal"]}));
    assert_eq!(Ok(scoping(&["public", "internal"], &[])), actual);
}

#[test]
fn a_universe_with_named_entries_round_trips_id_for_id_and_scope_set_for_scope_set() {
    let actual = decode(json!({
        "version": 1,
        "schemaScopes": ["viaduct:public", "viaduct:internal-tools", "listing-block"],
        "scopedSchemas": [
            {"id": "PUBLIC_API", "scopes": ["viaduct:public"]},
            {"id": "INTERNAL_TOOLS", "scopes": ["viaduct:public", "viaduct:internal-tools"]}
        ]
    }));
    let expected = scoping(
        &["viaduct:public", "viaduct:internal-tools", "listing-block"],
        &[
            ("PUBLIC_API", &["viaduct:public"]),
            ("INTERNAL_TOOLS", &["viaduct:public", "viaduct:internal-tools"]),
        ],
    );
    assert_eq!(Ok(expected), actual);
}

#[test]
fn version_rules() {
    assert!(decode(json!({"version": "1"})).is_ok());
    let null = json!({"version": null, "schemaScopes": ["public"]});
    assert!(!fails_with(Codes::SCOPES_FILE_VERSION_MISSING, null).contains("null"));
    let unsupported = json!({"version": 2});
    assert!(fails_with(Codes::SCOPES_FILE_VERSION_UNSUPPORTED, unsupported).contains('2'));
    let missing = json!({"schemaScopes": ["public"]});
    assert!(fails_with(Codes::SCOPES_FILE_VERSION_MISSING, missing).contains("version: 1"));
    // Version gates the content checks, but not its sibling shape checks.
    assert_eq!(
        vec![Codes::SCOPES_FILE_VERSION_MISSING],
        codes(json!({"schemaScopes": ["1bad"]}))
    );
    assert_eq!(
        vec![
            Codes::SCOPES_FILE_UNKNOWN_KEY,
            Codes::SCOPES_FILE_VERSION_MISSING,
            Codes::SCOPES_FILE_WRONG_TYPE
        ],
        codes(json!({"typo": 1, "schemaScopes": "public"}))
    );
}

#[test]
fn unknown_keys_are_rejected_at_both_levels() {
    let m = fails_with(
        Codes::SCOPES_FILE_UNKNOWN_KEY,
        json!({"version": 1, "schemaScopes": ["public"], "schemaScope": ["public"]}),
    );
    assert!(m.contains("[schemaScope]"), "{m}");
    let m = fails_with(
        Codes::SCOPES_FILE_UNKNOWN_KEY,
        json!({"version": 1, "schemaScopes": ["public"],
            "scopedSchemas": [{"id": "PUBLIC_API", "scopes": ["public"], "publish": true}]}),
    );
    assert!(m.contains("publish") && m.contains("scopedSchemas[0]"), "{m}");
}

#[test]
fn wrong_shapes_are_rejected() {
    for v in [
        json!({"version": 1, "schemaScopes": "public"}),
        json!({"version": 1, "schemaScopes": ["public"], "scopedSchemas": {"A": ["public"]}}),
        json!({"version": 1, "schemaScopes": ["public"], "scopedSchemas": ["PUBLIC_API"]}),
        json!({"version": 1, "schemaScopes": ["public"], "scopedSchemas": [{"scopes": ["public"]}]}),
    ] {
        fails_with(Codes::SCOPES_FILE_WRONG_TYPE, v);
    }
    let m = fails_with(Codes::SCOPES_FILE_WRONG_TYPE, json!({"version": 1, "schemaScopes": [7]}));
    assert_eq!("schemaScopes[0] must be a scope ID, but was int '7'.", m);
}

#[test]
fn yaml_colon_typos_get_a_matching_hint() {
    let with = |element: Value| {
        fails_with(
            Codes::SCOPES_FILE_WRONG_TYPE,
            json!({"version": 1, "schemaScopes": [element]}),
        )
    };
    let m = with(json!({"viaduct": "public"}));
    assert!(m.contains("viaduct:public") && m.contains("no space after the colon"), "{m}");
    let m = with(json!({}));
    assert!(m.contains("must be a scope ID") && !m.contains("null"), "{m}");
    let m = with(json!({"viaduct": null}));
    assert!(m.contains("'- viaduct'") && !m.contains("null"), "{m}");
}

#[test]
fn a_declared_but_empty_scope_list_is_rejected() {
    let m = fails_with(Codes::SCHEMA_SCOPES_EMPTY, json!({"version": 1, "schemaScopes": []}));
    assert!(m.contains("Omit the key"), "{m}");
    fails_with(Codes::SCHEMA_SCOPES_EMPTY, json!({"version": 1, "schemaScopes": null}));
}

#[test]
fn duplicates_are_rejected() {
    let m = fails_with(
        Codes::SCHEMA_SCOPE_DUPLICATE_ID,
        json!({"version": 1, "schemaScopes": ["public", "internal", "public"]}),
    );
    assert!(m.contains("[public]"), "{m}");
    let m = fails_with(
        Codes::SCOPED_SCHEMA_DUPLICATE_ID,
        json!({"version": 1, "schemaScopes": ["public", "internal"], "scopedSchemas": [
            {"id": "PUBLIC_API", "scopes": ["public"]},
            {"id": "PUBLIC_API", "scopes": ["internal"]}]}),
    );
    assert!(m.contains("PUBLIC_API"), "{m}");
}

#[test]
fn malformed_and_reserved_ids_are_rejected() {
    let universe = |id: &str| json!({"version": 1, "schemaScopes": ["public", id]});
    fails_with(Codes::SCOPE_ID_FORMAT_INVALID, universe("1bad"));
    fails_with(Codes::SCOPE_ID_FORMAT_INVALID, universe("*"));
    let entry = |id: &str| {
        json!({"version": 1, "schemaScopes": ["public"],
            "scopedSchemas": [{"id": id, "scopes": ["public"]}]})
    };
    fails_with(Codes::SCHEMA_ID_FORMAT_INVALID, entry("kebab-case"));
    for reserved in SchemaScopingValidator::RESERVED_SCHEMA_IDS {
        fails_with(Codes::SCHEMA_ID_RESERVED, entry(reserved));
    }
}

#[test]
fn an_entry_selecting_no_scopes_is_rejected() {
    for scopes in [json!([]), Value::Null] {
        let m = fails_with(
            Codes::SCOPED_SCHEMA_EMPTY_SCOPES,
            json!({"version": 1, "schemaScopes": ["public"],
                "scopedSchemas": [{"id": "PUBLIC_API", "scopes": scopes}]}),
        );
        assert!(m.contains("BASE"), "{m}");
    }
}

#[test]
fn cross_property_violations_are_rejected() {
    fails_with(
        Codes::SCOPED_SCHEMAS_WITHOUT_UNIVERSE,
        json!({"version": 1, "scopedSchemas": [{"id": "PUBLIC_API", "scopes": ["public"]}]}),
    );
    let m = fails_with(
        Codes::SCOPED_SCHEMA_UNKNOWN_SCOPE,
        json!({"version": 1, "schemaScopes": ["public"],
            "scopedSchemas": [{"id": "PUBLIC_API", "scopes": ["public", "secret"]}]}),
    );
    assert!(m.contains("secret"), "{m}");
}

#[test]
fn shape_findings_are_reported_together_and_suppress_content_checks() {
    assert_eq!(
        vec![Codes::SCOPES_FILE_UNKNOWN_KEY, Codes::SCOPES_FILE_WRONG_TYPE],
        codes(json!({"version": 1, "typo": 1, "schemaScopes": "public"}))
    );
}

#[test]
fn content_findings_are_aggregated_across_entries_in_document_order() {
    assert_eq!(
        vec![Codes::SCHEMA_ID_FORMAT_INVALID, Codes::SCOPED_SCHEMA_EMPTY_SCOPES],
        codes(json!({"version": 1, "schemaScopes": ["public"], "scopedSchemas": [
            {"id": "1bad", "scopes": ["public"]}, {"id": "AlsoBad", "scopes": []}]}))
    );
}
