// Ported from core/shared/scoping/src/test/kotlin/viaduct/scoping/SchemaScopingManifestTest.kt
use vd_shared_utils::class_loader::EmbeddedClassLoader;

use crate::schema_scoping::SchemaScoping;
use crate::schema_scoping_manifest::SchemaScopingManifest as Manifest;
use crate::tests::schema_scoping_test::{scoping, set};
use crate::scoping_error_codes::ScopingErrorCodes as Codes;

const SOURCE: &str = "jar:file:/app.jar!/META-INF/viaduct/schema-scoping-manifest/application/generated/viaduct.core/schema-scoping.json";

fn example() -> SchemaScoping {
    scoping(
        &["extras", "default"],
        &[("publicSchemaWithExtras", &["extras", "default"]), ("publicSchema", &["default"])],
    )
}
fn parse(json: &str) -> SchemaScoping {
    Manifest::parse(json.as_bytes(), SOURCE).unwrap()
}
#[track_caller]
fn rejected(json: &str) -> String {
    let m = Manifest::parse(json.as_bytes(), SOURCE).expect_err(json).to_string();
    assert!(m.contains(SOURCE), "{json}\n{m}");
    m
}

#[test]
fn definitions_survive_a_round_trip() {
    for s in [example(), scoping(&["default"], &[])] {
        assert_eq!(s, parse(&Manifest::encode(&s)));
    }
}

#[test]
fn the_json_field_names_are_the_ones_a_producer_has_to_write() {
    assert_eq!(
        concat!(
            r#"{"schemaScopes":["default","extras"],"#,
            r#""scopedSchemas":[{"id":"publicSchema","scopes":["default"]},"#,
            r#"{"id":"publicSchemaWithExtras","scopes":["default","extras"]}],"#,
            r#""version":"1"}"#
        ),
        Manifest::encode(&example())
    );
}

#[test]
fn a_bare_numeric_version_is_accepted_as_the_yaml_decoder_accepts_it() {
    let s = parse(r#"{"schemaScopes":["default"],"version":1}"#);
    assert_eq!(set(&["default"]), s.scope_universe);
}

#[test]
fn producer_errors_the_declaration_decoder_rejects_are_rejected_here_too() {
    for (code, json) in [
        (
            Codes::SCOPES_FILE_VERSION_UNSUPPORTED,
            r#"{"schemaScopes":["default"],"version":"2"}"#,
        ),
        (
            Codes::SCOPED_SCHEMA_DUPLICATE_ID,
            r#"{"schemaScopes":["a","b"],"scopedSchemas":[{"id":"A","scopes":["a"]},{"id":"A","scopes":["b"]}],"version":"1"}"#,
        ),
        (
            Codes::SCOPED_SCHEMA_EMPTY_SCOPES,
            r#"{"schemaScopes":["a"],"scopedSchemas":[{"id":"A","scopes":[]}],"version":"1"}"#,
        ),
        (Codes::SCOPE_ID_FORMAT_INVALID, r#"{"schemaScopes":["*"],"version":"1"}"#),
        (
            Codes::SCHEMA_ID_RESERVED,
            r#"{"schemaScopes":["a"],"scopedSchemas":[{"id":"BASE","scopes":["a"]}],"version":"1"}"#,
        ),
        (Codes::SCOPES_FILE_VERSION_MISSING, r#"{"schemaScopes":["a"]}"#),
        (
            Codes::SCOPES_FILE_UNKNOWN_KEY,
            r#"{"schemaScopes":["a"],"version":"1","future":true}"#,
        ),
        (
            Codes::SCOPED_SCHEMA_UNKNOWN_SCOPE,
            r#"{"schemaScopes":["default"],"scopedSchemas":[{"id":"A","scopes":["typo"]}],"version":"1"}"#,
        ),
    ] {
        let m = rejected(json);
        assert!(m.contains(code), "{json}\n{m}");
    }
}

#[test]
fn a_repeated_key_is_rejected_rather_than_resolved_to_its_last_occurrence() {
    rejected(r#"{"schemaScopes":["a"],"schemaScopes":["b"],"version":"1"}"#);
    rejected(
        r#"{"schemaScopes":["a","b"],"scopedSchemas":[{"id":"A","scopes":["a"],"scopes":["b"]}],"version":"1"}"#,
    );
}

#[test]
fn unreadable_or_trailing_content_is_rejected() {
    let valid = Manifest::encode(&example());
    rejected(&format!("{valid}{valid}"));
    rejected("not json");
    rejected("null");
    rejected("");
}

#[test]
fn a_manifest_declaring_nothing_is_rejected_rather_than_read_as_unscoped() {
    assert!(rejected("{}").contains("declares no scope universe"));
}

#[test]
fn load_accepts_at_most_one_manifest() {
    let encoded = Manifest::encode(&example());
    let mut loader = EmbeddedClassLoader::new();
    assert_eq!(None, Manifest::load(&loader).unwrap());
    loader.add(Manifest::RESOURCE_PATH, encoded.as_bytes());
    assert_eq!(Some(example()), Manifest::load(&loader).unwrap());
    loader.add(Manifest::RESOURCE_PATH, encoded.as_bytes());
    let m = Manifest::load(&loader).unwrap_err().to_string();
    assert!(m.contains("Found 2") && m.contains(Manifest::RESOURCE_PATH), "{m}");
}
