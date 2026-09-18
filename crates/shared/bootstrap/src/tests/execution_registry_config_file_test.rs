// Ported from core/shared/bootstrap/src/test/kotlin/viaduct/bootstrap/ExecutionRegistryConfigFileTest.kt
use crate::config_key::ConfigKey;
use crate::execution_registry::*;
use serde_json::{json, Map, Value};

type Config = ExecutionRegistryConfigFile;

fn parse(s: &str) -> Result<Config, ExecutionRegistryError> {
    Config::parse(s.as_bytes())
}
#[track_caller]
fn illegal_argument(r: Result<Config, ExecutionRegistryError>, expected: &str) {
    match r {
        Err(ExecutionRegistryError::IllegalArgument(m)) => assert!(m.contains(expected), "{m}"),
        other => panic!("expected IllegalArgument, got {other:?}"),
    }
}
#[track_caller]
fn decode_error(r: Result<Config, ExecutionRegistryError>, expected: &str) {
    match r {
        Err(ExecutionRegistryError::Decode(m)) => assert!(m.contains(expected), "{m}"),
        other => panic!("expected Decode, got {other:?}"),
    }
}
fn resolver_class(name: &str) -> Map<String, Value> {
    Map::from_iter([("resolverClass".to_owned(), Value::from(name))])
}

fn full_config() -> Config {
    Config {
        tenant_name: Some("data/todo".into()),
        api_name: Some(KOTLIN_API_NAME.into()),
        nodes: vec![NodeEntryConfig {
            type_name: "Todo".into(),
            is_batching: true,
            is_selective: false,
            attribution: "example.TodoNodeResolver".into(),
            tenant_api_data: resolver_class("example.TodoNodeResolver"),
        }],
        fields: vec![FieldEntryConfig {
            type_name: "Todo".into(),
            field_name: "title".into(),
            is_batching: false,
            is_selective: true,
            attribution: "example.TitleResolver".into(),
            object_selections: Some(SelectionsBlockConfig {
                selections: "fragment _ on Todo { id }".into(),
                variables_providers: vec![VariableProviderEntryConfig {
                    provided_variables: [("includeDetails".to_owned(), "! Boolean".to_owned())].into(),
                    provider_variables_api_data: ProviderVariablesAPIData {
                        type_: "fromArgument".into(),
                        path: "detailed".into(),
                    },
                }],
            }),
            query_selections: Some(SelectionsBlockConfig {
                selections: "fragment _ on Query { viewer { id } }".into(),
                variables_providers: vec![],
            }),
            tenant_api_data: resolver_class("example.TitleResolver"),
        }],
        bootstrap_class: Some("example.TodoBootstrapper".into()),
        named_fragments: vec!["fragment TodoFields on Todo { id title }".into()],
        ..Config::new("example.Factory")
    }
}

#[test]
fn default_service_defined_manifests_serialize_and_parse_as_version_two() {
    let config = Config::new("example.Factory");
    let json = config.to_json();
    assert!(json.contains(r#""version":"2""#));
    assert!(json.contains(r#""injectionStrategy":"SE_DEFINED""#));
    assert_eq!(config, parse(&json).unwrap());
}

#[test]
fn parse_defaults_a_missing_version_to_the_current_version() {
    assert_eq!("2", parse(r#"{"executorFactory":"example.Factory"}"#).unwrap().version);
}

#[test]
fn parse_accepts_the_current_version() {
    let c = parse(r#"{"version":"2","executorFactory":"example.Factory"}"#).unwrap();
    assert_eq!("2", c.version);
}

#[test]
fn parse_rejects_an_unsupported_version() {
    let r = || parse(r#"{"version":"999","executorFactory":"example.Factory"}"#);
    illegal_argument(r(), "version '999'");
    illegal_argument(r(), "expected '2'");
}

#[test]
fn a_fully_populated_config_survives_a_round_trip() {
    assert_eq!(full_config(), parse(&full_config().to_json()).unwrap());
}

/// Covers upstream's flag-name test and more: a round trip alone would hide a name
/// misspelled in both directions.
#[test]
fn every_wire_name_is_spelled_as_producers_write_it() {
    let actual: Value = serde_json::from_str(&full_config().to_json()).unwrap();
    let expected = json!({
        "version": "2",
        "executorFactory": "example.Factory",
        "tenantName": "data/todo",
        "apiName": "kotlin",
        "nodes": [{
            "typeName": "Todo", "isBatching": true, "isSelective": false,
            "attribution": "example.TodoNodeResolver",
            "tenantAPIData": {"resolverClass": "example.TodoNodeResolver"}
        }],
        "fields": [{
            "typeName": "Todo", "fieldName": "title", "isBatching": false, "isSelective": true,
            "attribution": "example.TitleResolver",
            "objectSelections": {
                "selections": "fragment _ on Todo { id }",
                "variablesProviders": [{
                    "providedVariables": {"includeDetails": "! Boolean"},
                    "providerVariablesAPIData": {"type": "fromArgument", "path": "detailed"}
                }]
            },
            "querySelections": {
                "selections": "fragment _ on Query { viewer { id } }",
                "variablesProviders": []
            },
            "tenantAPIData": {"resolverClass": "example.TitleResolver"}
        }],
        "bootstrapClass": "example.TodoBootstrapper",
        "namedFragments": ["fragment TodoFields on Todo { id title }"],
        "injectionStrategy": "SE_DEFINED"
    });
    assert_eq!(expected, actual);
}

#[test]
fn optional_fields_fall_back_to_their_defaults() {
    let parsed = parse(r#"{"version":"2","executorFactory":"example.Factory"}"#).unwrap();
    assert_eq!(Config::new("example.Factory"), parsed);
}

#[test]
fn explicit_strategies_parse_by_wire_name() {
    let c = parse(r#"{"executorFactory":"f","injectionStrategy":"SE_DEFINED"}"#).unwrap();
    assert_eq!(InjectionStrategy::SE_DEFINED, c.injection_strategy);
    let none = r#"{"version":"2","executorFactory":"f","injectionStrategy":"NONE","bootstrapClass":null}"#;
    let c = parse(none).unwrap();
    assert_eq!(InjectionStrategy::NONE, c.injection_strategy);
    assert!(c.to_json().contains(r#""injectionStrategy":"NONE""#));
    assert_eq!(c, parse(&c.to_json()).unwrap());
}

#[test]
fn none_requires_an_explicit_version_in_the_json() {
    illegal_argument(
        parse(r#"{"executorFactory":"example.Factory","injectionStrategy":"NONE"}"#),
        "NONE requires an explicit execution registry version",
    );
}

#[test]
fn a_null_manifest_is_rejected() {
    illegal_argument(parse("null"), "must contain a JSON object");
}

#[test]
fn unknown_strategy_names_ordinals_and_null_are_rejected() {
    for value in [r#""CUSTOM""#, "0", "null"] {
        let json = format!(r#"{{"executorFactory":"f","injectionStrategy":{value}}}"#);
        decode_error(parse(&json), "injectionStrategy");
    }
}

#[test]
fn none_forbids_a_bootstrap_class() {
    decode_error(
        parse(r#"{"version":"2","executorFactory":"f","injectionStrategy":"NONE","bootstrapClass":"example.Bootstrap"}"#),
        "NONE requires bootstrapClass to be omitted or null",
    );
}

#[test]
fn version_one_only_supports_service_injection() {
    let c = parse(r#"{"version":"1","executorFactory":"example.Factory"}"#).unwrap();
    assert_eq!(InjectionStrategy::SE_DEFINED, c.injection_strategy);
    decode_error(
        parse(r#"{"version":"1","executorFactory":"f","injectionStrategy":"NONE"}"#),
        "NONE requires execution registry version '2'",
    );
}

#[test]
fn a_config_carrying_fields_this_version_does_not_know_still_parses() {
    let c = parse(r#"{"version":"2","executorFactory":"f","somethingNewer":{"a":1}}"#).unwrap();
    assert_eq!("f", c.executor_factory);
}

#[test]
fn the_executor_factory_is_not_part_of_a_configs_identity() {
    let full = full_config();
    let other = Config { executor_factory: "example.OtherFactory".into(), ..full.clone() };
    assert_ne!(full, other);
    let key = |c: Config| ConfigKey::new(c.tenant_name.unwrap(), c.api_name.unwrap());
    assert_eq!(key(full), key(other));
}

#[test]
fn the_default_api_name_is_a_stable_wire_value() {
    assert_eq!("kotlin", KOTLIN_API_NAME);
}

#[test]
fn api_names_accept_existing_identifiers_and_versionless_plugin_marker_coordinates() {
    for name in [
        "java",
        KOTLIN_API_NAME,
        "builtin_query_node2",
        "dev.example.supplemental-plugin:dev.example.supplemental-plugin.gradle.plugin",
    ] {
        Config::require_valid_api_name(name).unwrap();
    }
}

#[test]
fn api_names_reject_malformed_identifiers_and_plugin_marker_coordinates() {
    for name in [
        "",
        "  ",
        "my api",
        "kotlin-api",
        "kotlin.api",
        "1kotlin",
        "dev..example:dev..example.gradle.plugin",
        "dev.example_plugin:dev.example_plugin.gradle.plugin",
        "dev.example:dev.other.gradle.plugin",
        "dev.example:dev.example.gradle.plugin:1.0",
    ] {
        let e = Config::require_valid_api_name(name).unwrap_err().to_string();
        assert!(e.contains("versionless Gradle plugin marker coordinate"), "{name}");
    }
}

#[test]
fn a_config_key_renders_as_the_documented_pair_form() {
    assert_eq!("<data/todo, kotlin>", ConfigKey::new("data/todo", KOTLIN_API_NAME).to_string());
}

#[test]
fn a_config_renders_its_own_contents_when_diagnostics_print_it() {
    assert!(format!("{:?}", full_config()).contains("data/todo"));
}
