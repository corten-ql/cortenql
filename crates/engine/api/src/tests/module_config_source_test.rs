// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/bootstrap/executionregistry/ModuleConfigSourceTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::config_key::ConfigKey;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_service_api::input_stream_source::InputStreamSource;

// Kotlin line 12
pub struct ModuleConfigSourceTest {

}

impl ModuleConfigSourceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_extracts_both_key_fields_out_of_the_config_json(&self) {
        let source = ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned()));
        assert_eq!("data/todo".to_owned(), source.tenant_name);
        assert_eq!("kotlin".to_owned(), source.api_name);
    }

    pub fn from_retains_the_original_source_object(&self) {
        let stream = config("data/todo".to_owned(), "kotlin".to_owned());
        assert_same(stream, ModuleConfigSource::from(stream)::source);
    }

    pub fn from_rejects_a_config_with_no_tenant_name(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 38");
        assert!(todo!("translate PostfixExpression at Kotlin line 46").contains("must include tenantName".to_owned()), ex.message);
    }

    pub fn from_rejects_a_config_with_no_api_name(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 51");
        assert!(todo!("translate PostfixExpression at Kotlin line 59").contains("non-blank apiName".to_owned()), ex.message);
    }

    pub fn from_rejects_a_config_with_a_blank_api_name(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 64");
        assert!(todo!("translate PostfixExpression at Kotlin line 67").contains("non-blank apiName".to_owned()), ex.message);
    }

    pub fn key_renders_as_the_documented_pair_form(&self) {
        let source = ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned()));
        assert_eq!(ConfigKey::new("data/todo".to_owned(), "kotlin".to_owned()), source.key);
        assert_eq!("<data/todo, kotlin>".to_owned(), source.key.to_string());
    }

    pub fn an_api_name_the_engine_does_not_declare_is_still_a_valid_key_half(&self) {
        let downstream = ModuleConfigSource::from(config("data/todo".to_owned(), "acme-dsl".to_owned()));
        assert_eq!(ConfigKey::new("data/todo".to_owned(), "acme-dsl".to_owned()), downstream.key);
    }

    pub fn require_unique_keys_accepts_one_config_per_key(&self) {
        let sources = vec![ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned())), ModuleConfigSource::from(config("data/todo".to_owned(), "other".to_owned())), ModuleConfigSource::from(config("data/other".to_owned(), "kotlin".to_owned()))];
        assert_eq!(sources, ModuleConfigSource::require_unique_keys(sources));
    }

    pub fn require_unique_keys_rejects_two_configs_claiming_the_same_key(&self) {
        let sources = vec![ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned(), "first".to_owned())), ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned(), "second".to_owned()))];
        let ex = todo!("translate CallExpression at Kotlin line 107");
        assert!(todo!("translate PostfixExpression at Kotlin line 110").contains("Duplicate execution registry config sources".to_owned()), ex.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 111").contains("<data/todo, kotlin>".to_owned()), ex.message);
    }

    pub fn require_unique_keys_rejects_duplicates_that_differ_only_in_executor_factory(&self) {
        let sources = vec![ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned(), "example.A".to_owned(), "a".to_owned())), ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned(), "example.B".to_owned(), "b".to_owned()))];
        todo!("translate CallExpression at Kotlin line 128");
    }

    pub fn config_contents_remain_stable_until_a_new_source_snapshot_is_loaded(&self) {
        let mut contents = config("data/todo".to_owned(), "kotlin".to_owned(), "example.OldFactory".to_owned());
        let stream = todo!("translate CallExpression at Kotlin line 136");
        let original = ModuleConfigSource::from(stream);
        contents = config("data/other".to_owned(), "kotlin".to_owned(), "example.NewFactory".to_owned());
        let replacement = ModuleConfigSource::from(stream);
        assert_eq!("data/todo".to_owned(), original.config.tenant_name);
        assert_eq!("example.OldFactory".to_owned(), original.config.executor_factory);
        assert_eq!("data/other".to_owned(), replacement.config.tenant_name);
        assert_eq!("example.NewFactory".to_owned(), replacement.config.executor_factory);
    }

    pub fn shared_config_snapshots_reject_mutations_of_nested_collections(&self) {
        let snapshot = ModuleConfigSource::from(InputStreamSource::from_string(todo!("translate StringTemplateExpression at Kotlin line 152").trim_indent(), "nested-config".to_owned()))::config;
        let node = snapshot.nodes.single();
        let field = snapshot.fields.single();
        let nested = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 182");
        let nested_map = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 183");
        let variables = require_not_null(field.object_selections).variables_providers;
        assert_eq!("original".to_owned(), nested_map["value".to_owned()]);
        todo!("translate CallExpression at Kotlin line 187");
        todo!("translate CallExpression at Kotlin line 188");
        todo!("translate CallExpression at Kotlin line 189");
        todo!("translate CallExpression at Kotlin line 190");
        todo!("translate CallExpression at Kotlin line 191");
        todo!("translate CallExpression at Kotlin line 192");
        todo!("translate CallExpression at Kotlin line 193");
        todo!("translate CallExpression at Kotlin line 194");
        todo!("translate CallExpression at Kotlin line 195");
        todo!("translate CallExpression at Kotlin line 196");
    }

    pub fn validated_config_collection_is_independent_of_the_caller_list(&self) {
        let original = ModuleConfigSource::from(config("data/todo".to_owned(), "kotlin".to_owned()));
        let inputs = vec![original];
        let snapshot = ModuleConfigSource::require_unique_keys(inputs);
        inputs.clear();
        assert_eq!(vec![original], snapshot);
        todo!("translate CallExpression at Kotlin line 210");
    }

    fn config(&self, tenant_name: String, api_name: String, executor_factory: String, name: String) -> InputStreamSource { InputStreamSource::from_string(todo!("translate StringTemplateExpression at Kotlin line 220").trim_indent(), name) }
}
