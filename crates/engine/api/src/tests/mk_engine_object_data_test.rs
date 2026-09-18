// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/MkEngineObjectDataTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_object_data::EngineObjectData;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 16
pub struct MkEngineObjectDataTest {
    pub schema: Inferred,
}

impl MkEngineObjectDataTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 18").trim_indent()) }
    }

    fn type_(&self, name: String) -> Inferred { self.schema.schema.get_object_type(name) }

    pub fn empty_top_level_map(&self) {
        let data = HashMap::new();
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn single_null_field(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 52"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn single_non_null_integer_field(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 59"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn null_and_non_null_integer_field(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 66"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn single_field_that_s_an_empty_list(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 73"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn single_field_that_s_a_list_of_mixed_nulls_and_non_nulls(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 80"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn nested_field_with_no_subfield_set(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 87"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn nested_field_with_all_test_cases(&self) {
        let nested_data = map_of(todo!("translate BinaryExpression at Kotlin line 95"), todo!("translate BinaryExpression at Kotlin line 96"));
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 98"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn list_nested_with_a_mix_of_nulls_and_nested(&self) {
        let nested_data1 = map_of(todo!("translate BinaryExpression at Kotlin line 105"));
        let nested_data2 = map_of(todo!("translate BinaryExpression at Kotlin line 106"), todo!("translate BinaryExpression at Kotlin line 106"));
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 107"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn nested_field_with_a_leaf_field(&self) {
        let leaf_data = map_of(todo!("translate BinaryExpression at Kotlin line 114"));
        let nested_data = map_of(todo!("translate BinaryExpression at Kotlin line 115"));
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 116"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        test(data, result);
    }

    pub fn accessing_unset_field_fails(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 123"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        todo!("translate CallExpression at Kotlin line 125");
    }

    pub fn accessing_unset_field_in_nested_object_fails(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 132"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        todo!("translate CallExpression at Kotlin line 134");
    }

    pub fn accessing_unset_field_in_leaf_object_fails(&self) {
        let nested_data = map_of(todo!("translate BinaryExpression at Kotlin line 141"));
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 142"));
        let result = create_engine_object_data(type_("Test".to_owned()), data);
        todo!("translate CallExpression at Kotlin line 144");
    }

    fn test(&self, expected: Option<KotlinAny>, actual: Option<KotlinAny>) {
        if expected == None {
            assert_null(actual);
            return;
        };
        assert_not_null(actual);
        todo!("translate PostfixExpression at Kotlin line 158");
        todo!("translate WhenExpression at Kotlin line 159");
    }
}
