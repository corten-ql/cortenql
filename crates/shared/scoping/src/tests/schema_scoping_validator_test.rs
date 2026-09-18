// Ported from core/shared/scoping/src/test/kotlin/viaduct/scoping/SchemaScopingValidatorTest.kt
use crate::schema_scoping::SchemaScoping;
use crate::tests::schema_scoping_test::scoping;
use crate::schema_scoping_validator::SchemaScopingValidator as V;
use crate::scoping_error_codes::ScopingErrorCodes as Codes;

#[test]
fn validate_scope_id_accepts_every_shape_the_grammar_must_admit() {
    for id in [
        "viaduct",
        "viaduct:public",
        "viaduct:internal-tools",
        "viaduct:__generated-types",
        "listing-block",
        "listing-block:private",
        "multi-hyphen-scope",
        // identifier shapes
        "public",
        "internal_v2",
        "admin",
        "a",
        "a0",
        "scope_with_underscores",
        "Public",
        "INTERNAL",
        "publicScope",
        "SCOPE1",
        "with-hyphen",
        "tail-",
    ] {
        assert_eq!(None, V::validate_scope_id(id), "{id}");
    }
}

#[test]
fn validate_scope_id_rejects_malformed_identifiers_and_the_wildcard() {
    for id in ["", "1scope", "_leading", "with space", "a:b:c", "trailing:", ":leading", "*"] {
        let e = V::validate_scope_id(id).unwrap_or_else(|| panic!("accepted {id:?}"));
        assert_eq!(Codes::SCOPE_ID_FORMAT_INVALID, e.code);
        assert!(e.message.contains(&format!("'{id}'")), "{}", e.message);
    }
}

#[test]
fn validate_schema_id_accepts_the_documented_identifier_styles() {
    for id in ["PUBLIC_API", "publicApi", "FullApi", "legacy_internal_api", "A", "a", "A0_b1"] {
        assert_eq!(None, V::validate_schema_id(id), "{id}");
    }
}

#[test]
fn validate_schema_id_rejects_malformed_identifiers() {
    for id in ["", "1Public", "_PublicApi", "PUBLIC-API", "public api", "kebab-case"] {
        let e = V::validate_schema_id(id).unwrap_or_else(|| panic!("accepted {id:?}"));
        assert_eq!(Codes::SCHEMA_ID_FORMAT_INVALID, e.code);
    }
}

#[test]
fn validate_schema_id_rejects_reserved_ids_ahead_of_format() {
    for id in V::RESERVED_SCHEMA_IDS {
        assert_eq!(Codes::SCHEMA_ID_RESERVED, V::validate_schema_id(id).unwrap().code);
    }
}

#[test]
fn validate_accepts_consistent_definitions() {
    for s in [
        SchemaScoping::empty(),
        scoping(&["public", "internal"], &[]),
        // An empty scope set is rejected by SchemaScopeDefinitions, not here.
        scoping(&["public", "internal"], &[("EMPTY_SET", &[])]),
        scoping(&["public", "internal"], &[("EMPTY_SET", &[]), ("PUBLIC_ONLY", &["public"])]),
    ] {
        assert!(V::validate(&s).is_empty(), "{s:?}");
    }
}

#[test]
fn validate_flags_scoped_schemas_declared_without_a_universe_and_nothing_else() {
    for s in [scoping(&[], &[("API", &["public"])]), scoping(&[], &[("API", &[])])] {
        let codes: Vec<_> = V::validate(&s).into_iter().map(|e| e.code).collect();
        assert_eq!(vec![Codes::SCOPED_SCHEMAS_WITHOUT_UNIVERSE], codes);
    }
}

#[test]
fn validate_flags_unknown_scope_references_with_offending_ids_in_the_message() {
    let errors = V::validate(&scoping(&["public"], &[("API", &["public", "secret", "missing"])]));
    assert_eq!(1, errors.len());
    assert_eq!(Codes::SCOPED_SCHEMA_UNKNOWN_SCOPE, errors[0].code);
    assert!(errors[0].message.contains("'API'"));
    assert!(errors[0].message.contains("[missing, secret]"));
}

#[test]
fn validate_explains_private_scopes_only_when_relevant() {
    let s = scoping(&["listing-block"], &[("PRIVATE_API", &["listing-block:private"])]);
    let e = &V::validate(&s)[0];
    assert!(e.message.contains(":private") && e.message.contains("@scope"), "{}", e.message);
    let e = &V::validate(&scoping(&["public"], &[("API", &["typo"])]))[0];
    assert!(!e.message.contains("@scope"), "{}", e.message);
}

#[test]
fn validate_aggregates_errors_across_multiple_scoped_schemas_in_deterministic_order() {
    let s = scoping(&["public"], &[("Zeta", &["missing_z"]), ("Alpha", &["missing_a"])]);
    let errors = V::validate(&s);
    assert_eq!(2, errors.len());
    assert!(errors[0].message.contains("'Alpha'"));
    assert!(errors[1].message.contains("'Zeta'"));
}
