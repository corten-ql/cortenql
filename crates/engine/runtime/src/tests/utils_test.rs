// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/UtilsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct UtilsTest {

}

impl UtilsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn type_no_wrappers(&self) {
        let t = Type::new(GraphQLInt);
        assert!(t.effectively_nullable);
        assert_same(t, t.unwrap_if_non_null);
        assert_same(t, t.unwrap_if_list);
        assert_false(t.is_non_null);
        assert_false(t.is_list);
    }

    pub fn type_non_null(&self) {
        let t = Type::new(non_null(GraphQLInt));
        assert_false(t.effectively_nullable);
        assert_same(t, t.unwrap_if_list);
        assert!(t.is_non_null);
        assert_eq!(GraphQLInt, t.unwrap_if_non_null.type_);
        assert_false(t.is_list);
    }

    pub fn type_list(&self) {
        let t = Type::new(list(GraphQLInt));
        assert_eq!(t, t.unwrap_if_non_null);
        assert_eq!(GraphQLInt, t.unwrap_if_list.type_);
        assert_false(t.is_non_null);
        assert!(t.is_list);
    }

    pub fn are_types_compatible_non_nullable_type_is_compatible_with_any_nullability(&self) {
        assert!(are_types_compatible(Type::new(GraphQLInt), Type::new(non_null(GraphQLInt))));
        assert!(are_types_compatible(Type::new(non_null(GraphQLInt)), Type::new(non_null(GraphQLInt))));
    }

    pub fn are_types_compatible_nullable_type_is_not_compatible_with_non_nullable_type(&self) {
        assert_false(are_types_compatible(Type::new(non_null(GraphQLInt)), Type::new(GraphQLInt)));
    }

    pub fn are_types_compatible_effectively_nullable_non_nullable_type_is_compatible_with_nullable_type(&self) {
        assert!(are_types_compatible(Type::new(GraphQLInt), Type::new(non_null(GraphQLInt)) + Type::property::nullable_traversal_path));
    }

    pub fn are_types_compatible_effectively_nullable_non_nullable_type_is_not_compatible_with_non_nullable_type(&self) {
        assert_false(are_types_compatible(Type::new(non_null(GraphQLInt)), Type::new(non_null(GraphQLInt)) + Type::property::nullable_traversal_path));
    }

    pub fn are_types_compatible_nullable_types_are_compatible_with_fields_that_have_a_default_value(&self) {
        assert!(are_types_compatible(Type::new(GraphQLInt) + Type::property::has_default, Type::new(GraphQLInt)));
        assert!(are_types_compatible(Type::new(non_null(GraphQLInt)) + Type::property::has_default, Type::new(GraphQLInt)));
    }

    pub fn are_types_compatible_fields_with_wrong_type_are_not_compatible_with_field_with_default_value(&self) {
        assert_false(are_types_compatible(Type::new(GraphQLInt) + Type::property::has_default, Type::new(GraphQLString)));
    }

    pub fn are_types_compatible_wrong_type_scalar_is_not_compatible_with_list_with_default_value(&self) {
        assert_false(are_types_compatible(Type::new(non_null(list(GraphQLString))) + Type::property::has_default, Type::new(GraphQLInt)));
    }

    pub fn are_types_compatible_scalar_type_is_coercible_to_list_type(&self) {
        assert!(are_types_compatible(Type::new(list(GraphQLInt)), Type::new(GraphQLInt)));
    }

    pub fn are_types_compatible_scalar_type_is_not_coercible_to_list_with_different_base_type(&self) {
        assert_false(are_types_compatible(Type::new(list(GraphQLInt)), Type::new(GraphQLString)));
    }

    pub fn are_types_compatible_non_null_scalar_to_nested_list(&self) {
        assert!(are_types_compatible(Type::new(non_null(list(non_null(list(non_null(GraphQLString)))))), Type::new(non_null(GraphQLString))));
    }

    pub fn are_types_compatible_list_is_coercible_to_list_of_list(&self) {
        assert!(are_types_compatible(Type::new(non_null(list(non_null(list(non_null(GraphQLString)))))), Type::new(non_null(list(non_null(GraphQLString))))));
    }

    pub fn are_types_compatible_nullable_scalar_is_coercible_to_non_nullable_list_with_nullable_base_type(&self) {
        assert!(are_types_compatible(Type::new(non_null(list(list(GraphQLString)))), Type::new(GraphQLString)));
    }

    pub fn are_types_compatible_nullable_list_elements_not_coercible_to_non_null_list_elements(&self) {
        assert_false(are_types_compatible(Type::new(list(non_null(GraphQLString))), Type::new(list(GraphQLString))));
    }

    pub fn are_types_compatible_effectively_nullable_list_is_compatible_with_the_same_nullable_list_type(&self) {
        assert!(are_types_compatible(Type::new(list(non_null(GraphQLString))), Type::new(list(non_null(GraphQLString))) + Type::property::nullable_traversal_path));
        assert!(are_types_compatible(Type::new(list(non_null(list(non_null(GraphQLInt))))), Type::new(list(non_null(list(non_null(GraphQLInt))))) + Type::property::nullable_traversal_path));
    }

    pub fn are_types_compatible_effectively_nullable_list_with_nullable_elements_is_not_compatible_with_non_null_elements(&self) {
        assert_false(are_types_compatible(Type::new(list(non_null(GraphQLString))), Type::new(list(GraphQLString)) + Type::property::nullable_traversal_path));
    }

    pub fn are_types_compatible_effectively_nullable_list_is_not_compatible_with_a_non_null_list(&self) {
        assert_false(are_types_compatible(Type::new(non_null(list(non_null(GraphQLBoolean)))), Type::new(list(non_null(GraphQLBoolean))) + Type::property::nullable_traversal_path));
        assert_false(are_types_compatible(Type::new(non_null(list(non_null(GraphQLBoolean)))), Type::new(list(non_null(GraphQLBoolean)))));
        assert_false(are_types_compatible(Type::new(non_null(list(non_null(GraphQLBoolean)))), Type::new(non_null(list(non_null(GraphQLBoolean)))) + Type::property::nullable_traversal_path));
    }

    pub fn are_types_compatible_list_is_not_coercible_to_scalar(&self) {
        assert_false(are_types_compatible(Type::new(GraphQLString), Type::new(list(GraphQLString))));
    }

    pub fn is_listish(&self) {
        assert_false(GraphQLInt::is_listish);
        assert!(list(GraphQLInt).is_listish);
        assert_false(non_null(GraphQLInt).is_listish);
        assert!(non_null(list(GraphQLInt)).is_listish);
        assert!(list(non_null(GraphQLInt)).is_listish);
        assert!(list(list(GraphQLInt)).is_listish);
    }
}
