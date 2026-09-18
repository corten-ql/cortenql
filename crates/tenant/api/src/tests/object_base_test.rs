// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/ObjectBaseTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::mocks::test_global_id;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_object_data_builder::EngineObjectDataBuilder;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 32
pub struct ObjectBaseTest {
    gql_schema: Inferred,
    internal_context: Inferred,
    execution_context: Inferred,
}

impl ObjectBaseTest {
    pub fn new() -> Self {
        Self { gql_schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.gql_schema, "viaduct.api.testschema".to_owned()), execution_context: self.internal_context.execution_context }
    }

    pub fn basic_test_with_builder(&self) { todo!("translate CallExpression at Kotlin line 44") }

    pub fn fetch_aliased_scalar(&self) { todo!("translate CallExpression at Kotlin line 69") }

    pub fn fetch_aliased_object_field(&self) { todo!("translate CallExpression at Kotlin line 83") }

    pub fn fetch_aliased_list_of_objects(&self) { todo!("translate CallExpression at Kotlin line 100") }

    pub fn test_list_of_object_with_builder(&self) { todo!("translate CallExpression at Kotlin line 121") }

    pub fn test_wrap_scalar_and_object(&self) { todo!("translate CallExpression at Kotlin line 146") }

    pub fn test_wrap_scalar_wrong_type_string(&self) { todo!("translate CallExpression at Kotlin line 166") }

    pub fn test_wrap_scalar_wrong_type_int(&self) { todo!("translate CallExpression at Kotlin line 185") }

    pub fn test_wrap_enum(&self) { todo!("translate CallExpression at Kotlin line 204") }

    pub fn test_wrap_enum_different_enum_type(&self) { todo!("translate CallExpression at Kotlin line 217") }

    pub fn test_wrap_enum_wrong_value(&self) { todo!("translate CallExpression at Kotlin line 230") }

    pub fn test_wrap_enum_wrong_type(&self) { todo!("translate CallExpression at Kotlin line 249") }

    pub fn test_enum_schema_version_skew_string_value_accepted_for_runtime_schema(&self) { todo!("translate CallExpression at Kotlin line 273") }

    pub fn test_wrap_interface(&self) { todo!("translate CallExpression at Kotlin line 315") }

    pub fn test_wrap_interface_wrong_object_type(&self) { todo!("translate CallExpression at Kotlin line 333") }

    pub fn test_wrap_interface_wrong_type_not_engine_object_data(&self) { todo!("translate CallExpression at Kotlin line 357") }

    pub fn test_wrap_object_wrong_type(&self) { todo!("translate CallExpression at Kotlin line 375") }

    pub fn test_wrap_list_wrong_base_type(&self) { todo!("translate CallExpression at Kotlin line 399") }

    pub fn test_wrap_list_wrong_type(&self) { todo!("translate CallExpression at Kotlin line 427") }

    pub fn test_wrap_list_wrong_with_null(&self) { todo!("translate CallExpression at Kotlin line 452") }

    pub fn test_wrap_list_wrong_with_null_base_type(&self) { todo!("translate CallExpression at Kotlin line 475") }

    pub fn test_wrapping_framework_error_null_value(&self) { todo!("translate CallExpression at Kotlin line 498") }

    pub fn test_unwrapping_framework_errors(&self) { todo!("translate CallExpression at Kotlin line 522") }

    pub fn test_unwrapping_wrong_object_type_in_list_element_is_caught_despite_type_erasure(&self) { todo!("translate CallExpression at Kotlin line 532") }

    pub fn test_wrap_backing_data(&self) { todo!("translate CallExpression at Kotlin line 546") }

    pub fn test_wrap_list_backing_data(&self) { todo!("translate CallExpression at Kotlin line 574") }

    pub fn test_noderef_fetch(&self) { todo!("translate CallExpression at Kotlin line 613") }

    pub fn test_root_field_reference_field_access_throws_immediately(&self) { todo!("translate CallExpression at Kotlin line 629") }

    pub fn test_various_exceptions(&self) { todo!("translate CallExpression at Kotlin line 637") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectBaseTest_BadE1 {
    A
}

pub struct ObjectBaseTest_NR {
    pub type_: Inferred,
}

impl ObjectBaseTest_NR {
    pub fn new() -> Self {
        Self { type_: gql_schema.schema.get_object_type("O1".to_owned()) }
    }
}

pub struct ObjectBaseTest_MockRootFieldRef {
    pub type_name: String,
    pub root_field_path: Inferred,
    pub type_: Inferred,
    pub args: Inferred,
}

impl ObjectBaseTest_MockRootFieldRef {
    pub fn new(type_name: String) -> Self {
        Self { type_name, root_field_path: vec!["_factories".to_owned(), "create".to_owned()], type_: gql_schema.schema.get_object_type(type_name), args: HashMap::new() }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { error("should not be called".to_owned()) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { error("should not be called".to_owned()) }

    pub async fn fetch_selections(&self) -> Vec<String> { error("should not be called".to_owned()) }
}

pub struct ObjectBaseTest_BuggyBuilder {

}

impl ObjectBaseTest_BuggyBuilder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn int_field(&self, v: Option<KotlinAny>) -> BuggyBuilder {
        put_internal("intField".to_owned(), v);
        return self;
    }

    pub fn object_field(&self, v: Option<KotlinAny>) -> BuggyBuilder {
        put_internal("objectField".to_owned(), v);
        return self;
    }

    pub fn build(&self) -> Inferred { O2::new(context, build_engine_object_data()) }
}

pub struct ObjectBaseTest_BuggyO1Builder {

}

impl ObjectBaseTest_BuggyO1Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn list_field(&self, v: Option<KotlinAny>) -> BuggyO1Builder {
        put_internal("listField".to_owned(), v);
        return self;
    }

    pub fn build(&self) -> Inferred { O1::new(context, build_engine_object_data()) }
}

pub struct ObjectBaseTest_TestObject {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl ObjectBaseTest_TestObject {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub async fn get_int_field_or_throw(&self) -> i32 { get_strict_internal("intField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 697"), None) }

    pub async fn get_int_field(&self) -> Option<i32> { get_soft_internal("intField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 699"), None) }

    pub async fn get_argumented_field_or_throw(&self) -> Option<String> { get_strict_internal("argumentedField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 701"), None) }

    pub async fn get_argumented_field(&self) -> Option<String> { get_soft_internal("argumentedField".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 703"), None) }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct ObjectBaseTest_TestObject_Builder {
    pub context: InternalContext,
    pub type_: GraphQLObjectType,
    pub base_engine_object_data: Option<Sync>,
}

impl ObjectBaseTest_TestObject_Builder {
    pub fn new(context: InternalContext, type_: GraphQLObjectType, base_engine_object_data: Option<Sync>) -> Self {
        Self { context, type_, base_engine_object_data }
    }

    pub fn int_field(&self, value: i32) -> Builder {
        put_internal("intField".to_owned(), value);
        return self;
    }

    pub fn argumented_field(&self, value: Option<String>) -> Builder {
        put_internal("argumentedField".to_owned(), value);
        return self;
    }

    pub fn build(&self) -> Inferred { TestObject::new(context, build_engine_object_data()) }
}

pub struct ObjectBaseTest_ToBuilderTests {

}

impl ObjectBaseTest_ToBuilderTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_builder_preserves_unmodified_fields(&self) { todo!("translate CallExpression at Kotlin line 742") }

    pub fn to_builder_allows_multiple_field_overrides(&self) { todo!("translate CallExpression at Kotlin line 758") }

    pub fn to_builder_throws_on_node_reference(&self) {
        let node_ref = todo!("translate ObjectLiteralExpression at Kotlin line 775");
        let test_object = TestObject::new(internal_context, node_ref);
        let exception = todo!("translate CallExpression at Kotlin line 781");
        assert!(todo!("translate PostfixExpression at Kotlin line 785").contains("Cannot call toBuilder()".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 786").contains("NodeReference".to_owned()));
    }

    pub fn to_builder_throws_on_root_field_reference(&self) {
        let test_object = TestObject::new(internal_context, MockRootFieldRef::new("O2".to_owned()));
        let exception = todo!("translate CallExpression at Kotlin line 793");
        assert!(todo!("translate PostfixExpression at Kotlin line 797").contains("Cannot call toBuilder()".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 798").contains("RootFieldReference".to_owned()));
    }

    pub fn to_builder_with_no_overrides_creates_equivalent_object(&self) { todo!("translate CallExpression at Kotlin line 803") }

    pub fn fetch_or_null_returns_value_on_success(&self) { todo!("translate CallExpression at Kotlin line 817") }

    pub fn fetch_or_null_rethrows_unset_field_exception(&self) { todo!("translate CallExpression at Kotlin line 829") }

    pub fn fetch_or_null_rethrows_unset_field_exception_from_node_reference(&self) { todo!("translate CallExpression at Kotlin line 839") }

    pub fn chained_to_builder_calls_work_correctly(&self) { todo!("translate CallExpression at Kotlin line 852") }
}
