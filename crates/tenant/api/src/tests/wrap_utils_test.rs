// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/WrapUtilsTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;

// Kotlin line 17
pub struct WrapUtilsTest {
    schema: Inferred,
    internal_context: Inferred,
}

impl WrapUtilsTest {
    pub fn new() -> Self {
        Self { schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.schema, "viaduct.api.testschema".to_owned()) }
    }

    pub fn wrap_enum_simple(&self) {
        assert_eq!(E1::a, wrap_enum(self.internal_context, self.schema.schema.get_type_as("E1".to_owned()), "A".to_owned()));
    }

    pub fn wrap_enum_throws_on_unknown_value(&self) {
        todo!("translate CallExpression at Kotlin line 31");
    }

    pub fn wrap_enum_returns_null_for_undefined(&self) {
        assert_null(wrap_enum(self.internal_context, self.schema.schema.get_type_as("E1".to_owned()), "UNDEFINED".to_owned()));
    }

    pub fn wrap_input_object_simple(&self) {
        let inp = wrap_input_object(self.internal_context, Input2::reflection, self.schema.schema.get_type_as("Input2".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 57")));
        assert_eq!("foo".to_owned(), inp.string_field);
    }

    pub fn wrap_output_object_simple(&self) { todo!("translate CallExpression at Kotlin line 64") }
}
