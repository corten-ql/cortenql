// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/FeatureTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine::Engine;
use crate::engine_object_data::EngineObjectData;
use crate::engine_schema::EngineSchema;
use crate::graph_ql_build_error::GraphQLBuildError;
use vd_shared_graphql::tests::result_stream_assertion::assert_json_stream;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 26
pub fn run_feature_test(receiver: MockTenantModuleBootstrapper, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, block: Inferred) -> Inferred { to_engine_test_module().run_feature_test(without_default_query_node_resolvers, schema, engine_config, block) }

// Kotlin line 75
pub fn run_feature_test(receiver: EngineTestModule, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, block: Inferred) -> Inferred { run_standard_viaduct_feature_test(false, without_default_query_node_resolvers, schema, engine_config, block) }

// Kotlin line 91
pub fn run_standard_viaduct_feature_test(receiver: EngineTestModule, engine2_enabled: bool, without_default_query_node_resolvers: bool, schema: Option<EngineSchema>, engine_config: Option<EngineConfiguration>, lenient_resolver_validation: bool, block: Inferred) {
    let config = engine_config.unwrap_or_else(|| EngineConfiguration::feature_test_default);
    let schema_id = SchemaId::Scoped::new("engine-feature-test".to_owned(), set_of("engine-feature-test".to_owned()));
    let schema_configuration = SchemaConfiguration::from_schema(full_schema, HashSet::new());
    schema_configuration.register_schema(schema_id, todo!("translate LambdaExpression at Kotlin line 109"));
// REVIEW excluded engine selector:     let builder = StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(mock_executor_registry))::with_executor_registry_config_sources(vec![to_module_config_source()])::with_checker_executor_factory(MockCheckerExecutorFactory::new(checker_executors, type_checker_executors))::with_schema_configuration(schema_configuration)::allow_subscriptions(true)::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, config.flag_manager))::with_data_fetcher_exception_handler(config.data_fetcher_exception_handler)::with_resolver_error_reporter(config.resolver_error_reporter)::with_data_fetcher_error_builder(config.resolver_error_builder)::with_instrumentation(config.additional_instrumentation, config.chain_instrumentation_with_defaults)::with_coroutine_interop(config.coroutine_interop)::with_resolver_instrumentation(config.resolver_instrumentation)::with_field_selectivity_provider(config.field_selectivity_provider)::with_materialized_field_value_reader(config.materialized_field_value_reader)::with_global_id_codec(config.global_id_codec);
    if lenient_resolver_validation { builder.with_lenient_resolver_validation() };
    todo!("translate SafeQualifiedExpression at Kotlin line 133");
    if config.airbnb_bypass_policy_check_during_completion {
        builder.enable_airbnb_bypass_do_not_use(config.tenant_name_resolver);
    };
    if without_default_query_node_resolvers {
        builder.without_default_query_node_resolvers();
    };
    let viaduct = todo!("translate TryExpression at Kotlin line 142");
    FeatureTest::new(viaduct, schema_id)::block();
}

// Kotlin line 152
pub fn feature_test_default() -> EngineConfiguration { todo!("property initialization at Kotlin line 152") }

// Kotlin line 158
pub struct FeatureTest {
    viaduct: StandardViaduct,
    schema_id: SchemaId,
    pub engine: Engine,
}

impl FeatureTest {
    pub fn new(viaduct: StandardViaduct, schema_id: SchemaId) -> Self {
        Self { viaduct, schema_id, engine: todo!("derive property at Kotlin line 162") }
    }

    pub fn run_query(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> ExecutionResult { execute(query, variables) }

    pub fn run_query_within(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout_millis: i64) -> ExecutionResult {
        todo!("translate CallExpression at Kotlin line 183");
        return execute(query, variables, timeout_millis);
    }

    pub fn reactive_query(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> Flow<ExecutionResult> { self.viaduct.reactive_execute(ExecutionInput::create(query, variables, Any::new()), self.schema_id) }

    pub fn assert_json(&self, expected_json: String) { self.real_assert_json(expected_json) }

    pub fn assert_json_stream(&self, expected_json: String) {
        todo!("translate CallExpression at Kotlin line 205");
    }

    fn execute(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, timeout_millis: Option<i64>) -> ExecutionResult {
        let input = ExecutionInput::create(query, variables, Any::new());
        let result = todo!("translate CallExpression at Kotlin line 224");
        todo!("translate AnnotatedExpression at Kotlin line 231");
    }
}

// Kotlin line 236
fn unwrap_build_failure(error: KotlinError) -> KotlinError { todo!("translate WhenExpression at Kotlin line 237") }

// Kotlin line 242
pub async fn fetch_as<T>(receiver: EngineObjectData, selection: String) -> Inferred { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 242") }

// Kotlin line 244
pub fn get_as<T>(receiver: Sync, selection: String) -> Inferred { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 244") }

// Kotlin line 246
pub fn get_as<T>(receiver: HashMap<String, Option<KotlinAny>>, key: String) -> Inferred { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 246") }
