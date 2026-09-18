// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/MocksAdditionalTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::viaduct_schema_load_exception::ViaductSchemaLoadException;
use crate::coordinate::Coordinate;
use crate::resolver_metadata::ResolverMetadata;
use crate::variables_resolver::VariablesResolver;
use vd_engine_runtime::tests::mocks::create_dispatcher_registry;

// Kotlin line 18
pub struct MocksAdditionalTest {

}

impl MocksAdditionalTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn mock_field_unbatched_resolver_executor_with_selection_set(&self) {
        let selection_set = create_rss("TestType".to_owned(), "aField bIntField".to_owned());
        let resolver_id = "TestType.field1".to_owned();
        let executor = MockFieldUnbatchedResolverExecutor::new(selection_set, resolver_id);
        assert_false(executor.is_batching);
        assert_eq!(selection_set, executor.object_selection_set);
        assert_eq!(ResolverMetadata::for_mock("mock-field-unbatched-resolver".to_owned()), executor.metadata);
        assert_eq!(resolver_id, executor.resolver_id);
    }

    pub fn mock_field_batch_resolver_executor_with_batching(&self) {
        let resolver_id = "TestType.field1".to_owned();
        let executor = MockFieldBatchResolverExecutor::new(resolver_id);
        assert!(executor.is_batching);
        assert_eq!(ResolverMetadata::for_mock("mock-field-batch-resolver".to_owned()), executor.metadata);
        assert_eq!(resolver_id, executor.resolver_id);
    }

    pub fn mock_field_resolver_executor_null_companion_object(&self) {
        let null_resolver = MockFieldUnbatchedResolverExecutor::null;
        assert_not_null(null_resolver);
        assert_null(null_resolver.object_selection_set);
        assert_eq!(ResolverMetadata::for_mock("mock-field-unbatched-resolver".to_owned()), null_resolver.metadata);
    }

    pub fn mock_node_resolver_executor_basic_properties(&self) {
        let resolver = todo!("translate CallExpression at Kotlin line 51");
        assert_eq!("TestBatchNode".to_owned(), resolver.type_name);
    }

    pub fn mock_variables_resolver_properties(&self) {
        let resolver = todo!("translate CallExpression at Kotlin line 57");
        assert_eq!(set_of("var1".to_owned(), "var2".to_owned()), resolver.variable_names);
    }

    pub fn mock_checker_executor_with_custom_required_selection_sets(&self) {
        let selection_sets = map_of(todo!("translate BinaryExpression at Kotlin line 63"));
        let executor = MockCheckerExecutor::new(selection_sets);
        assert_eq!(selection_sets, executor.required_selection_sets);
    }

    pub fn mock_checker_executor_factory_functionality(&self) {
        let field_checker = MockCheckerExecutor::new();
        let type_checker = MockCheckerExecutor::new();
        let mock_schema = MockSchema::mk("type TestType { testField: String } type TestNode implements Node { id: ID! }".to_owned());
        let factory = MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 76")), map_of(todo!("translate BinaryExpression at Kotlin line 77")));
        assert_same(field_checker, factory.checker_executor_for_field(mock_schema, "TestType".to_owned(), "testField".to_owned()));
        assert_null(factory.checker_executor_for_field(mock_schema, "TestType".to_owned(), "nonExistent".to_owned()));
        assert_same(type_checker, factory.checker_executor_for_type(mock_schema, "TestNode".to_owned()));
        assert_null(factory.checker_executor_for_type(mock_schema, "NonExistent".to_owned()));
    }

    pub fn mock_tenant_module_bootstrapper_builder_resolver_function(&self) {
        let module = todo!("translate CallExpression at Kotlin line 89");
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(1, resolvers.len());
        todo!("translate DestructuringDeclaration at Kotlin line 103");
        assert_eq!(Coordinate::new("TestType".to_owned(), "testField".to_owned()), coordinate);
        assert_not_null(executor.object_selection_set);
    }

    pub fn mock_tenant_module_bootstrapper_builder_node_resolver_function(&self) {
        let module = todo!("translate CallExpression at Kotlin line 110");
        let node_resolvers = module.node_resolver_executors.to_list();
        assert_eq!(1, node_resolvers.len());
        todo!("translate DestructuringDeclaration at Kotlin line 121");
        assert_eq!("TestNode".to_owned(), type_name);
        executor.should_be_instance_of();
    }

    pub fn mock_tenant_module_bootstrapper_builder_node_batch_resolver_function(&self) {
        let module = todo!("translate CallExpression at Kotlin line 128");
        let resolver_executors = module.node_resolver_executors.to_list();
        assert_eq!(1, resolver_executors.len());
        todo!("translate DestructuringDeclaration at Kotlin line 139");
        assert_eq!("TestBatchNode".to_owned(), type_name);
        resolver.should_be_instance_of();
    }

    pub fn mock_tenant_module_bootstrapper_builder_mixed_resolvers(&self) {
        let module = todo!("translate CallExpression at Kotlin line 146");
        assert_eq!(2, module.field_resolver_executors.count());
        assert_eq!(2, module.node_resolver_executors.count());
    }

    pub fn samples_test_schema_structure(&self) {
        let schema = Samples::test_schema;
        assert_not_null(schema.schema.get_object_type("TestType".to_owned()));
        assert_not_null(schema.schema.get_object_type("TestNode".to_owned()));
        assert_not_null(schema.schema.query_type);
        let test_type = schema.schema.get_object_type("TestType".to_owned());
        assert_not_null(test_type.get_field_definition("aField".to_owned()));
        assert_not_null(test_type.get_field_definition("bIntField".to_owned()));
        assert_not_null(test_type.get_field_definition("parameterizedField".to_owned()));
        assert_not_null(test_type.get_field_definition("cField".to_owned()));
        assert_not_null(test_type.get_field_definition("dField".to_owned()));
    }

    pub fn samples_mock_tenant_module_structure(&self) {
        let module = Samples::mock_tenant_module;
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(6, resolvers.len());
        let coordinates = resolvers.todo!("translate CallExpression at Kotlin line 190").to_set();
        assert_eq!(set_of(Coordinate::new("TestType".to_owned(), "aField".to_owned()), Coordinate::new("TestType".to_owned(), "bIntField".to_owned()), Coordinate::new("TestType".to_owned(), "parameterizedField".to_owned()), Coordinate::new("TestType".to_owned(), "cField".to_owned()), Coordinate::new("TestType".to_owned(), "dField".to_owned()), Coordinate::new("TestType".to_owned(), "batchField".to_owned())), coordinates);
        let node_resolvers = module.node_resolver_executors.to_list();
        assert_eq!(2, node_resolvers.len());
        let unbatched_resolver = node_resolvers[0];
        unbatched_resolver.second.should_be_instance_of();
        assert_eq!("TestNode".to_owned(), unbatched_resolver.first);
        let resolver = node_resolvers[1];
        resolver.second.should_be_instance_of();
        assert_eq!("TestBatchNode".to_owned(), resolver.first);
    }

    pub fn mk_rss_helper_function(&self) {
        let rss = create_rss("TestType".to_owned(), "aField bIntField".to_owned());
        assert_not_null(rss.selections);
        assert_eq!(vec![], rss.variables_resolvers);
        let variables_resolver = VariablesResolver::empty;
        let rss_with_vars = create_rss("TestType".to_owned(), "aField".to_owned(), vec![variables_resolver]);
        assert_eq!(vec![variables_resolver], rss_with_vars.variables_resolvers);
    }

    pub fn mk_dispatcher_registry_helper_function_structure(&self) {
        let field_unbatched_resolver_executor = MockFieldUnbatchedResolverExecutor::null;
        let field_batch_resolver_executor = MockFieldBatchResolverExecutor::new("Test.fieldBatch".to_owned());
        let node_unbatched_resolver_executor = MockNodeUnbatchedResolverExecutor::new();
        let node_batch_resolver_executor = MockNodeBatchResolverExecutor::new("TestNodeBatch".to_owned());
        let checker = MockCheckerExecutor::new();
        let registry = create_dispatcher_registry(map_of(todo!("translate BinaryExpression at Kotlin line 237"), todo!("translate BinaryExpression at Kotlin line 237")), map_of(todo!("translate BinaryExpression at Kotlin line 238"), todo!("translate BinaryExpression at Kotlin line 238")), map_of(todo!("translate BinaryExpression at Kotlin line 239")), map_of(todo!("translate BinaryExpression at Kotlin line 240")));
        assert_not_null(registry.get_field_checker_dispatcher("Test".to_owned(), "field".to_owned()));
        assert_not_null(registry.get_type_checker_dispatcher("TestNode".to_owned()));
    }

    pub fn mk_engine_object_data_basic_properties(&self) {
        let object_type = Samples::test_schema::schema::get_object_type("TestType".to_owned());
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 251"), todo!("translate BinaryExpression at Kotlin line 251"));
        let mock_data = create_engine_object_data(object_type, data);
        assert_eq!(object_type, mock_data.type_);
        data.todo!("translate CallExpression at Kotlin line 255");
    }

    pub fn mock_schema_minimal_schema_structure(&self) {
        let schema = MockSchema::minimal;
        assert_not_null(schema.schema.query_type);
        assert_not_null(schema.schema.query_type.get_field_definition("empty".to_owned()));
    }

    pub fn mock_schema_mk_helper_function(&self) {
        let schema = MockSchema::mk("extend type Query { testField: String }".to_owned());
        assert_not_null(schema.schema.query_type);
        assert_not_null(schema.schema.query_type.get_field_definition("testField".to_owned()));
    }

    pub fn create_schema_with_wiring_rejects_existing_default_schema_components_by_default(&self) {
        todo!("translate CallExpression at Kotlin line 274");
    }

    pub fn create_schema_with_wiring_supports_generated_schemas_with_existing_default_schema_components(&self) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 291").trim_indent(), true, true);
        assert_not_null(schema.schema.query_type.get_field_definition("testField".to_owned()));
        assert_not_null(schema.schema.get_object_type("PageInfo".to_owned()).get_field_definition("VIADUCT_IGNORE".to_owned()));
    }

    pub fn mock_tenant_module_bootstrapper_empty_constructor(&self) {
        let empty_module = MockTenantModuleBootstrapper::new(MockSchema::minimal);
        assert_eq!(0, empty_module.field_resolver_executors.count());
        assert_eq!(0, empty_module.node_resolver_executors.count());
    }

    pub fn mock_checker_executor_factory_with_null_inputs(&self) {
        let mock_schema = MockSchema::mk("type AnyType { anyField: String }".to_owned());
        let factory = MockCheckerExecutorFactory::new();
        assert_null(factory.checker_executor_for_field(mock_schema, "AnyType".to_owned(), "anyField".to_owned()));
        assert_null(factory.checker_executor_for_type(mock_schema, "AnyType".to_owned()));
    }
}
