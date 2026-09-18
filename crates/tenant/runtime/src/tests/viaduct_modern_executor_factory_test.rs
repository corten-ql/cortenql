// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/bootstrap/ViaductModernExecutorFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_resolver_base::FieldResolverBase;
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::node_resolver_base::NodeResolverBase;
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::tests::test_node::TestBatchNode;
use vd_tenant_api::tests::test_node::TestNode;
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseBatchedNodeResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedNodeResolver;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::node_resolver_for::NodeResolverFor;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_shared_bootstrap::execution_registry::ProviderVariablesAPIData;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use vd_shared_bootstrap::execution_registry::VariableProviderEntryConfig;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 51
pub struct ViaductModernExecutorFactoryTest {
    schema: Inferred,
    pkg: Inferred,
    fragment_with_variable: String,
}

impl ViaductModernExecutorFactoryTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk("type TestType { aField: String }".to_owned()), pkg: todo!("translate ClassLiteralExpression at Kotlin line 152").java.name, fragment_with_variable: format!("fragment _ on Query { flagField, testBatchField @include(if: \{}) }", x) }
    }

    fn factory(&self) -> Inferred { ViaductModernExecutorFactory::new(CodeInjector::naive, "viaduct.api.bootstrap.test.grts".to_owned(), ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 158").java.name)) }

    fn field_entry(&self, type_name: String, field_name: String, resolver_simple_name: String, resolver_base_simple_name: String, is_batching: bool, has_arguments: bool, query_type_name: String, object_selections: Option<SelectionsBlockConfig>, query_selections: Option<SelectionsBlockConfig>, tenant_metadata: HashMap<String, Option<KotlinAny>>) -> Inferred { FieldEntryConfig::new(type_name, field_name, is_batching, false, format!("{}.{}", type_name, field_name), object_selections, query_selections, map_of(todo!("translate BinaryExpression at Kotlin line 181"), todo!("translate BinaryExpression at Kotlin line 182"), todo!("translate BinaryExpression at Kotlin line 183"), todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185"))) }

    fn node_entry(&self, type_name: String, resolver_simple_name: String, resolver_base_simple_name: String, is_batching: bool, tenant_metadata: HashMap<String, Option<KotlinAny>>) -> Inferred { NodeEntryConfig::new(type_name, is_batching, false, type_name, map_of(todo!("translate BinaryExpression at Kotlin line 201"), todo!("translate BinaryExpression at Kotlin line 202"), todo!("translate BinaryExpression at Kotlin line 203"))) }

    pub fn create_field_resolver_executor_non_batching_field_produces_non_batching_executor(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned()), self.schema);
        assert(!executor.is_batching);
    }

    pub fn create_field_resolver_executor_batching_field_produces_batching_executor(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("TestBatchFieldResolver".to_owned(), "TestBatchFieldResolverBase".to_owned(), true), self.schema);
        assert(executor.is_batching);
    }

    pub fn create_field_resolver_executor_is_batching_true_but_no_batch_resolve_throws(&self) {
        todo!("translate CallExpression at Kotlin line 233");
    }

    pub fn create_field_resolver_executor_non_batching_field_with_batch_adapter_throws(&self) {
        todo!("translate CallExpression at Kotlin line 247");
    }

    pub fn create_field_resolver_executor_unknown_resolver_class_throws_class_not_found_exception(&self) {
        todo!("translate CallExpression at Kotlin line 260");
    }

    pub fn create_field_resolver_executor_query_selections_fragment_type_condition_drives_selection_type_name(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned(), SelectionsBlockConfig::new("fragment _ on Query { __typename }".to_owned())), self.schema);
        assert(todo!("translate IsExpression at Kotlin line 289"));
    }

    pub fn create_field_resolver_executor_query_selections_with_no_fragment_definition_throws(&self) {
        todo!("translate CallExpression at Kotlin line 294");
    }

    pub fn generated_field_ownership_is_used_without_tenant_discovery(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 312"))), self.schema);
        assert_eq!("viaduct-data-test".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 316"));
    }

    pub fn explicit_unknown_ownership_remains_null_without_tenant_discovery(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned()), self.schema);
        assert_eq!(None, executor.metadata.tenant_metadata);
    }

    pub fn missing_generated_ownership_fails_instead_of_discovering_tenants(&self) {
        let entry = field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned());
        let error = todo!("translate CallExpression at Kotlin line 331");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 335"), error.message);
    }

    pub fn malformed_generated_ownership_fails_instead_of_discovering_tenants(&self) {
        let entry = field_entry("TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned());
        todo!("translate CallExpression at Kotlin line 343");
        vec![map_of(todo!("translate BinaryExpression at Kotlin line 346")), map_of(todo!("translate BinaryExpression at Kotlin line 346")), map_of(todo!("translate BinaryExpression at Kotlin line 346"))].todo!("translate CallExpression at Kotlin line 346");
    }

    pub fn create_node_resolver_executor_non_batching_node_produces_non_batching_executor(&self) {
        let executor = factory().create_node_resolver_executor(node_entry("TestNode".to_owned(), "TestNodeResolver".to_owned(), "TestNodeResolverBase".to_owned()), self.schema);
        assert(todo!("translate IsExpression at Kotlin line 361"));
        assert(!executor.is_batching);
    }

    pub fn generated_node_ownership_is_used_without_tenant_discovery(&self) {
        let executor = factory().create_node_resolver_executor(node_entry("TestNode".to_owned(), "TestNodeResolver".to_owned(), "TestNodeResolverBase".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 368"))), self.schema);
        assert_eq!("viaduct-data-test".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 371"));
    }

    pub fn missing_generated_node_ownership_fails_instead_of_discovering_tenants(&self) {
        let entry = node_entry("TestNode".to_owned(), "TestNodeResolver".to_owned(), "TestNodeResolverBase".to_owned());
        todo!("translate CallExpression at Kotlin line 377");
    }

    pub fn create_node_resolver_executor_batching_node_produces_batching_executor(&self) {
        let executor = factory().create_node_resolver_executor(node_entry("TestBatchNode".to_owned(), "TestBatchNodeResolver".to_owned(), "TestBatchNodeResolverBase".to_owned(), true), self.schema);
        assert(executor.is_batching);
    }

    pub fn create_node_resolver_executor_is_batching_true_but_no_batch_resolve_throws(&self) {
        todo!("translate CallExpression at Kotlin line 393");
    }

    pub fn create_node_resolver_executor_non_batching_node_with_batch_adapter_throws(&self) {
        todo!("translate CallExpression at Kotlin line 403");
    }

    pub fn create_node_resolver_executor_unknown_resolver_class_throws_class_not_found_exception(&self) {
        todo!("translate CallExpression at Kotlin line 413");
    }

    fn variable_provider(&self, name: String, source: String, path: String) -> Inferred { VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 440")), ProviderVariablesAPIData::new(source, path)) }

    fn field_entry_with_query_selections(&self, selections: SelectionsBlockConfig) -> Inferred { field_entry("Query".to_owned(), "aField".to_owned(), "TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned(), selections) }

    pub fn create_field_resolver_executor_from_argument_variable_provider_is_wired_correctly(&self) {
        let executor = factory().create_field_resolver_executor(field_entry_with_query_selections(SelectionsBlockConfig::new(self.fragment_with_variable, vec![VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 461")), ProviderVariablesAPIData::new("fromArgument".to_owned(), "flagField".to_owned()))])), self.schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 469")), executor.argument_variables.variables);
        assert_eq!(HashMap::new(), executor.object_field_variables.variables);
        assert_eq!(HashMap::new(), executor.query_field_variables.variables);
        assert_null(executor.variables_from_function_provider);
    }

    pub fn create_field_resolver_executor_from_object_field_variable_provider_is_wired_correctly(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("Query".to_owned(), "aField".to_owned(), "TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned(), SelectionsBlockConfig::new(self.fragment_with_variable, vec![VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 487")), ProviderVariablesAPIData::new("fromObjectField".to_owned(), "flagField".to_owned()))])), self.schema);
        assert_eq!(HashMap::new(), executor.argument_variables.variables);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 496")), executor.object_field_variables.variables);
        assert_eq!(HashMap::new(), executor.query_field_variables.variables);
        assert_null(executor.variables_from_function_provider);
    }

    pub fn create_field_resolver_executor_from_query_field_variable_provider_is_wired_correctly(&self) {
        let executor = factory().create_field_resolver_executor(field_entry_with_query_selections(SelectionsBlockConfig::new(self.fragment_with_variable, vec![VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 509")), ProviderVariablesAPIData::new("fromQueryField".to_owned(), "flagField".to_owned()))])), self.schema);
        assert_eq!(HashMap::new(), executor.argument_variables.variables);
        assert_eq!(HashMap::new(), executor.object_field_variables.variables);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 519")), executor.query_field_variables.variables);
        assert_null(executor.variables_from_function_provider);
    }

    pub fn create_field_resolver_executor_variable_maps_collect_both_selection_blocks_in_both_resolver_modes(&self) {
        let object_selections = SelectionsBlockConfig::new(todo!("translate StringTemplateExpression at Kotlin line 526").trim_indent(), vec![variable_provider("objectArgument".to_owned(), "fromArgument".to_owned(), "first.flag".to_owned()), variable_provider("objectFieldFromObject".to_owned(), "fromObjectField".to_owned(), "flagField".to_owned()), variable_provider("queryFieldFromObject".to_owned(), "fromQueryField".to_owned(), "flagField".to_owned())]);
        let query_selections = SelectionsBlockConfig::new(todo!("translate StringTemplateExpression at Kotlin line 541").trim_indent(), vec![variable_provider("queryArgument".to_owned(), "fromArgument".to_owned(), "second.flag".to_owned()), variable_provider("objectFieldFromQuery".to_owned(), "fromObjectField".to_owned(), "flagField".to_owned()), variable_provider("queryFieldFromQuery".to_owned(), "fromQueryField".to_owned(), "flagField".to_owned())]);
        todo!("translate ForExpression at Kotlin line 556");
    }

    pub fn create_field_resolver_executor_variables_provider_runs_directly_in_both_resolver_modes(&self) { todo!("translate CallExpression at Kotlin line 590") }

    pub fn create_field_resolver_executor_unknown_variable_provider_type_throws(&self) {
        todo!("translate CallExpression at Kotlin line 630");
    }

    pub fn create_field_resolver_executor_empty_providers_yields_executor_without_variables(&self) {
        let executor = factory().create_field_resolver_executor(field_entry("Query".to_owned(), "aField".to_owned(), "TestFieldResolver".to_owned(), "TestFieldResolverBase".to_owned()), self.schema);
        assert_eq!(HashMap::new(), executor.argument_variables.variables);
        assert_eq!(HashMap::new(), executor.object_field_variables.variables);
        assert_eq!(HashMap::new(), executor.query_field_variables.variables);
        assert_null(executor.variables_from_function_provider);
    }
}

pub struct ViaductModernExecutorFactoryTest_TestFieldResolverBase {

}

impl ViaductModernExecutorFactoryTest_TestFieldResolverBase {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("missing body at Kotlin line 57") }

    pub async fn invoke_field_resolver(&self, context: BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 60"))) }
}

pub struct ViaductModernExecutorFactoryTest_TestFieldResolverBase_Context {
    inner: FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny>,
}

impl ViaductModernExecutorFactoryTest_TestFieldResolverBase_Context {
    pub fn new(inner: FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny>) -> Self {
        Self { inner }
    }
}

pub struct ViaductModernExecutorFactoryTest_TestFieldResolver {

}

impl ViaductModernExecutorFactoryTest_TestFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "hello".to_owned() }
}

pub struct ViaductModernExecutorFactoryTest_TestFieldResolverWithVariables {

}

impl ViaductModernExecutorFactoryTest_TestFieldResolverWithVariables {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "hello".to_owned() }
}

pub struct ViaductModernExecutorFactoryTest_TestFieldResolverWithVariables_Provider {

}

impl ViaductModernExecutorFactoryTest_TestFieldResolverWithVariables_Provider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<NoArguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 78")) }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchFieldResolverBase {

}

impl ViaductModernExecutorFactoryTest_TestBatchFieldResolverBase {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, ctxs: Vec<Context>) -> Vec<FieldValue<String>> { todo!("missing body at Kotlin line 86") }

    pub async fn invoke_field_batch_resolver(&self, contexts: Vec<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>) -> Option<KotlinAny> { batch_resolve(contexts.todo!("translate CallExpression at Kotlin line 89")) }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchFieldResolverBase_Context {
    inner: FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny>,
}

impl ViaductModernExecutorFactoryTest_TestBatchFieldResolverBase_Context {
    pub fn new(inner: FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny>) -> Self {
        Self { inner }
    }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchFieldResolver {

}

impl ViaductModernExecutorFactoryTest_TestBatchFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, ctxs: Vec<Context>) -> Vec<FieldValue<String>> { vec![] }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchFieldResolverWithVariables {

}

impl ViaductModernExecutorFactoryTest_TestBatchFieldResolverWithVariables {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, ctxs: Vec<Context>) -> Vec<FieldValue<String>> { vec![] }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchFieldResolverWithVariables_Provider {

}

impl ViaductModernExecutorFactoryTest_TestBatchFieldResolverWithVariables_Provider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<NoArguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 107")) }
}

pub struct ViaductModernExecutorFactoryTest_TestNodeResolverBase {

}

impl ViaductModernExecutorFactoryTest_TestNodeResolverBase {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> TestNode { todo!("missing body at Kotlin line 113") }

    pub async fn invoke_node_resolver(&self, context: NodeExecutionContext<KotlinAny>) -> Option<KotlinAny> { resolve(Context::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 116"))) }
}

pub struct ViaductModernExecutorFactoryTest_TestNodeResolverBase_Context {
    inner: NodeExecutionContext<TestNode>,
}

impl ViaductModernExecutorFactoryTest_TestNodeResolverBase_Context {
    pub fn new(inner: NodeExecutionContext<TestNode>) -> Self {
        Self { inner }
    }
}

pub struct ViaductModernExecutorFactoryTest_TestNodeResolver {

}

impl ViaductModernExecutorFactoryTest_TestNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> TestNode { TestNode::new() }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchNodeResolverBase {

}

impl ViaductModernExecutorFactoryTest_TestBatchNodeResolverBase {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, ctxs: Vec<Context>) -> HashMap<Context, FieldValue<TestBatchNode>> { todo!("missing body at Kotlin line 132") }

    pub async fn invoke_node_batch_resolver(&self, contexts: Vec<NodeExecutionContext<KotlinAny>>) -> HashMap<NodeExecutionContext<KotlinAny>, FieldValue<TestBatchNode>> {
        let wrapped_contexts = contexts.todo!("translate CallExpression at Kotlin line 136");
        return batch_resolve(wrapped_contexts).todo!("translate CallExpression at Kotlin line 137");
    }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchNodeResolverBase_Context {
    pub inner: NodeExecutionContext<TestBatchNode>,
}

impl ViaductModernExecutorFactoryTest_TestBatchNodeResolverBase_Context {
    pub fn new(inner: NodeExecutionContext<TestBatchNode>) -> Self {
        Self { inner }
    }
}

pub struct ViaductModernExecutorFactoryTest_TestBatchNodeResolver {

}

impl ViaductModernExecutorFactoryTest_TestBatchNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, ctxs: Vec<Context>) -> HashMap<Context, FieldValue<TestBatchNode>> { HashMap::new() }
}
