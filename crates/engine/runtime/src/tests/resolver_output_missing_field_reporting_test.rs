// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ResolverOutputMissingFieldReportingTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::tests::feature_test::feature_test_default;
use crate::resolver_output_context::ResolverOutputMissingFieldException;
use vd_service_api::error_reporter::ErrorReporter;

// Kotlin line 19
pub struct ResolverOutputMissingFieldReportingTest {

}

impl ResolverOutputMissingFieldReportingTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn missing_nullable_selective_resolver_output_is_reported_with_mat_resolution(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
// REVIEW excluded engine selector:         let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_mat_resolution), todo!("translate CallExpression at Kotlin line 26"));
        todo!("translate CallExpression at Kotlin line 29").todo!("translate CallExpression at Kotlin line 40");
        assert_eq!(1, reports.len());
        assert_eq!("value".to_owned(), reports.single().field_name);
        assert_eq!("Result".to_owned(), reports.single().parent_type);
    }

    pub fn explicit_null_selective_resolver_output_is_not_reported_with_mat_resolution(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
// REVIEW excluded engine selector:         let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_mat_resolution), todo!("translate CallExpression at Kotlin line 56"));
        todo!("translate CallExpression at Kotlin line 59").todo!("translate CallExpression at Kotlin line 72");
        assert!(reports.is_empty());
    }

    pub fn missing_nullable_selective_resolver_output_becomes_a_graph_ql_error_with_mat_resolution(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
// REVIEW excluded engine selector:         let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_mat_resolution, FlagManager::flags::enable_resolver_output_missing_field_errors), todo!("translate CallExpression at Kotlin line 90"));
        todo!("translate CallExpression at Kotlin line 93").todo!("translate CallExpression at Kotlin line 104");
        assert_eq!(1, reports.len());
    }

    pub fn missing_nullable_resolver_output_is_reported_without_a_graph_ql_error(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
        let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::disabled, todo!("translate CallExpression at Kotlin line 132"));
        todo!("translate CallExpression at Kotlin line 135").todo!("translate CallExpression at Kotlin line 143");
        assert_eq!(1, reports.len());
        assert_eq!("value".to_owned(), reports.single().field_name);
        assert_eq!("Result".to_owned(), reports.single().parent_type);
        assert_eq!(None, reports.single().resolvers);
        assert_not_null(reports.single().request_context);
    }

    pub fn missing_nullable_resolver_output_becomes_an_oer_field_error_when_enabled(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
// REVIEW excluded engine selector:         let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_resolver_output_missing_field_errors), todo!("translate CallExpression at Kotlin line 164"));
        todo!("translate CallExpression at Kotlin line 167").todo!("translate CallExpression at Kotlin line 175");
        assert_eq!(1, reports.len());
        assert_eq!("value".to_owned(), reports.single().field_name);
        assert_eq!(None, reports.single().resolvers);
    }

    pub fn explicit_null_resolver_output_is_not_reported(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
// REVIEW excluded engine selector:         let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_resolver_output_missing_field_errors), todo!("translate CallExpression at Kotlin line 208"));
        todo!("translate CallExpression at Kotlin line 211").todo!("translate CallExpression at Kotlin line 221");
        assert!(reports.is_empty());
    }

    pub fn field_owned_by_another_resolver_is_not_reported_as_missing_from_parent_output(&self) {
        let reports = vec![];
        let result_type = schema.schema.get_object_type("Result".to_owned());
        let engine_configuration = EngineConfiguration::feature_test_default::copy(MockFlagManager::disabled, todo!("translate CallExpression at Kotlin line 235"));
        todo!("translate CallExpression at Kotlin line 238").todo!("translate CallExpression at Kotlin line 251");
        assert!(reports.is_empty());
    }
}

pub struct ResolverOutputMissingFieldReportingTest_Companion {
    pub schema: Inferred,
}

impl ResolverOutputMissingFieldReportingTest_Companion {
    pub fn new() -> Self {
        Self { schema: create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 261").trim_indent()) }
    }
}
