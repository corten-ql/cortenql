use std::io::Cursor;
use std::sync::{Arc, Mutex};

use serde_json::json;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_shared_bootstrap::config_key::ConfigKey;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_errors::throwable::IllegalArgumentException;

use super::failure;
use crate::module_config_source::ModuleConfigSource;

fn text(tenant: Option<&str>, api: Option<&str>, factory: &str) -> String {
    let mut config = json!({ "version": ExecutionRegistryConfigFile::CURRENT_VERSION, "executorFactory": factory });
    for (key, value) in [("tenantName", tenant), ("apiName", api)] {
        if let Some(value) = value {
            config[key] = value.into();
        }
    }
    config.to_string()
}
fn source(tenant: &str, api: &str, name: &str) -> ModuleConfigSource {
    let text = text(Some(tenant), Some(api), &format!("example.{name}"));
    ModuleConfigSource::from(InputStreamSource::from_string(text, name)).unwrap()
}

#[test]
fn the_key_comes_from_the_config() {
    // The engine does not need to know the API.
    for api in ["kotlin", "acme-dsl"] {
        let source = source("data/todo", api, "x");
        assert_eq!(("data/todo", api), (source.tenant_name(), source.api_name()));
        assert_eq!(&ConfigKey::new("data/todo", api), source.key());
        assert_eq!(format!("<data/todo, {api}>"), source.key().to_string());
    }
}
#[test]
fn both_names_are_required() {
    let message = |tenant, api| {
        let input = InputStreamSource::from_string(text(tenant, api, "example.Factory"), "broken");
        (*failure::<IllegalArgumentException>(ModuleConfigSource::from(input))).to_string()
    };
    assert!(message(None, Some("kotlin")).contains("must include tenantName"));
    assert!(message(Some("data/todo"), None).contains("non-blank apiName"));
    let blank = message(Some("data/todo"), Some("  "));
    assert!(blank.contains("non-blank apiName"), "{blank}");
}
#[test]
fn unique_keys() {
    let sources = [
        source("data/todo", "kotlin", "a"),
        source("data/todo", "other", "b"),
        source("data/other", "kotlin", "c"),
    ];
    ModuleConfigSource::require_unique_keys(&sources).unwrap();

    // The factories differ, but that does not matter.
    let sources = [source("data/todo", "kotlin", "first"), source("data/todo", "kotlin", "second")];
    let error = failure::<IllegalArgumentException>(ModuleConfigSource::require_unique_keys(&sources));
    let message = error.to_string();
    assert!(message.contains("Duplicate execution registry config sources"), "{message}");
    assert!(message.contains("<data/todo, kotlin> from ["), "{message}");
    assert!(message.contains("first") && message.contains("second"), "{message}");
}
#[test]
fn the_config_is_read_once() {
    let contents = Arc::new(Mutex::new(text(Some("data/todo"), Some("kotlin"), "example.Old")));
    let input = {
        let contents = contents.clone();
        InputStreamSource::new("changing", move || Ok(Cursor::new(contents.lock().unwrap().clone())))
    };
    let original = ModuleConfigSource::from(input.clone()).unwrap();
    *contents.lock().unwrap() = text(Some("data/other"), Some("kotlin"), "example.New");
    let replacement = ModuleConfigSource::from(input).unwrap();
    assert_eq!("example.Old", original.config().executor_factory);
    assert_eq!("data/todo", original.tenant_name());
    assert_eq!("example.New", replacement.config().executor_factory);
    assert_eq!("data/other", replacement.tenant_name());
}
