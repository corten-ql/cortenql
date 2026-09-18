// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/MockTenantModuleDSLTest.kt
use std::collections::{HashMap, HashSet};
use crate::checker_result::CheckerResult;
use crate::coordinate::Coordinate;
use crate::node_engine_object_data::NodeEngineObjectData;
use vd_engine_runtime::engine_object_data_factory::EngineObjectDataFactory;

// Kotlin line 19
pub struct MockTenantModuleDSLTest {

}

impl MockTenantModuleDSLTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn publishes_direct_callback_declarations_from_both_selection_blocks_in_both_executor_modes(&self) { todo!("translate CallExpression at Kotlin line 40") }

    pub fn field_with_value_without_field_with_value(&self) {
        let coord = todo!("translate BinaryExpression at Kotlin line 76");
        let module = todo!("translate CallExpression at Kotlin line 77");
        assert_eq!(42, module.resolve_field(coord));
    }

    pub fn field_with_value_from_context(&self) {
        let coord = todo!("translate BinaryExpression at Kotlin line 85");
        let module = todo!("translate CallExpression at Kotlin line 86");
        module.resolve_field(coord).should_be_instance_of();
    }

    pub fn field_checker_succeeds(&self) {
        let mut i_ran = false;
        let coord = todo!("translate BinaryExpression at Kotlin line 99");
        let module = todo!("translate CallExpression at Kotlin line 100");
        assert_same(CheckerResult::success, module.check_field(coord));
        assert!(i_ran);
    }

    pub fn field_checker_fails(&self) {
        let mut my_exception: Option<KotlinError> = None;
        let coord = todo!("translate BinaryExpression at Kotlin line 114");
        let module = todo!("translate CallExpression at Kotlin line 115");
        let result = module.check_field(coord);
        result.should_be_instance_of();
        assert_not_null(my_exception);
        assert_same(my_exception, result.error);
    }

    pub fn field_checker_with_object_selections_adds_to_checker_executors_map(&self) {
        let module = todo!("translate CallExpression at Kotlin line 137");
        assert_eq!(2, module.checker_executors.len());
        assert!(module.checker_executors.contains_key(Coordinate::new("TestType".to_owned(), "aField".to_owned())));
        assert!(module.checker_executors.contains_key(Coordinate::new("TestType".to_owned(), "cField".to_owned())));
        todo!("translate DestructuringDeclaration at Kotlin line 156");
        todo!("translate CallExpression at Kotlin line 157");
    }

    pub fn field_checker_with_multiple_object_selections(&self) {
        let module = todo!("translate CallExpression at Kotlin line 169");
        assert_eq!(1, module.checker_executors.len());
        let checker = module.checker_executors[Coordinate::new("TestType".to_owned(), "aField".to_owned())];
        assert_not_null(checker);
        assert_eq!(2, todo!("translate PostfixExpression at Kotlin line 183").required_selection_sets.len());
    }

    pub fn node_checker_with_object_selections_adds_to_type_checker_executors_map(&self) {
        let module = todo!("translate CallExpression at Kotlin line 188");
        assert_eq!(1, module.type_checker_executors.len());
        assert!(module.type_checker_executors.contains_key("TestNode".to_owned()));
    }

    pub fn resolver_with_metadata_configuration(&self) {
        let module = todo!("translate CallExpression at Kotlin line 204");
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(1, resolvers.len());
        let executor = resolvers[0].second;
        assert_eq!("mock:metadata-resolver-name".to_owned(), executor.metadata.to_tag_string());
        todo!("translate DestructuringDeclaration at Kotlin line 219");
        let test_object = create_engine_object_data(Samples::test_schema::schema::get_object_type("TestType".to_owned()), HashMap::new());
        let test_query = create_engine_object_data(Samples::test_schema::schema::get_object_type("Query".to_owned()), HashMap::new());
        todo!("translate CallExpression at Kotlin line 222");
    }

    pub fn resolver_with_variables_and_metadata_and_object_selections(&self) {
        let module = todo!("translate CallExpression at Kotlin line 236");
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(1, resolvers.len());
        let executor = resolvers[0].second;
        assert_eq!("mock:test-resolver".to_owned(), executor.metadata.to_tag_string());
        assert_not_null(executor.object_selection_set);
        todo!("translate DestructuringDeclaration at Kotlin line 254");
        let test_object = create_engine_object_data(Samples::test_schema::schema::get_object_type("TestType".to_owned()), HashMap::new());
        let test_query = create_engine_object_data(Samples::test_schema::schema::get_object_type("Query".to_owned()), HashMap::new());
        todo!("translate CallExpression at Kotlin line 257");
    }

    pub fn duplicate_field_with_value_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 271");
    }

    pub fn duplicate_field_resolver_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 281");
    }

    pub fn duplicate_node_resolver_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 295");
    }

    pub fn duplicate_node_batch_resolver_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 309");
    }

    pub fn duplicate_field_checker_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 327");
    }

    pub fn duplicate_node_checker_calls_throw_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 339");
    }

    pub fn field_scope_properties_access(&self) {
        let mut captured_schema: Option<KotlinAny> = None;
        let mut captured_type: Option<KotlinAny> = None;
        let mut captured_field_type: Option<KotlinAny> = None;
        let mut captured_coord: Option<KotlinAny> = None;
        todo!("translate CallExpression at Kotlin line 356");
        assert_eq!(Samples::test_schema, captured_schema);
        assert_eq!(Samples::test_schema::schema::get_object_type("TestType".to_owned()), captured_type);
        assert_eq!(Coordinate::new("TestType".to_owned(), "aField".to_owned()), captured_coord);
        assert_not_null(captured_field_type);
    }

    pub fn field_with_both_resolver_and_checker(&self) {
        let module = todo!("translate CallExpression at Kotlin line 375");
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(1, resolvers.len());
        assert_eq!(1, module.checker_executors.len());
    }

    pub fn node_with_both_resolver_and_checker(&self) {
        let module = todo!("translate CallExpression at Kotlin line 394");
        let node_executors = module.node_resolver_executors.to_list();
        assert_eq!(1, node_executors.len());
        assert_eq!(1, module.type_checker_executors.len());
        todo!("translate DestructuringDeclaration at Kotlin line 410");
        todo!("translate CallExpression at Kotlin line 411");
    }

    pub fn resolver_without_object_selections_has_null_selection_set(&self) {
        let module = todo!("translate CallExpression at Kotlin line 424");
        let resolvers = module.field_resolver_executors.to_list();
        assert_eq!(1, resolvers.len());
        let executor = resolvers[0].second;
        assert_eq!(None, executor.object_selection_set);
        todo!("translate DestructuringDeclaration at Kotlin line 439");
        let test_object = create_engine_object_data(Samples::test_schema::schema::get_object_type("TestType".to_owned()), HashMap::new());
        let test_query = create_engine_object_data(Samples::test_schema::schema::get_object_type("Query".to_owned()), HashMap::new());
        todo!("translate CallExpression at Kotlin line 442");
    }

    pub fn complex_dsl_combination(&self) {
        let module = todo!("translate CallExpression at Kotlin line 456");
        assert_eq!(2, module.field_resolver_executors.count());
        assert_eq!(2, module.node_resolver_executors.count());
        assert_eq!(1, module.checker_executors.len());
        assert_eq!(1, module.type_checker_executors.len());
    }

    pub fn schema_metadata_is_reused_by_context_mocks(&self) {
        let sdl = "extend type Query {x:Int}".to_owned();
        let schema = create_schema(sdl);
        todo!("translate CallExpression at Kotlin line 507").context_mocks.todo!("translate CallExpression at Kotlin line 509");
    }
}

pub struct MockTenantModuleDSLTest_Companion {
    empty_args: Inferred,
    empty_object_map: Inferred,
    schema_sdl: String,
}

impl MockTenantModuleDSLTest_Companion {
    pub fn new() -> Self {
        Self { empty_args: HashMap::new(), empty_object_map: HashMap::new(), schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 24") }
    }
}
