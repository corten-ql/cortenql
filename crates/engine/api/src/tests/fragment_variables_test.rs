// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/fragment/FragmentVariablesTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct FragmentVariablesTest {

}

impl FragmentVariablesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_empty(&self) {
        let test_subject = FragmentVariables::empty;
        let arg: FragmentVariable<Option<i32>>;
        let arg2: FragmentVariable<Option<String>>;
        let arg3 = test_subject.get_enum("arg3".to_owned());
        assert_eq!("null".to_owned(), arg.value.to_string());
        assert_eq!("null".to_owned(), arg2.value.to_string());
        assert_eq!("null".to_owned(), arg3.value.to_string());
    }

    pub fn test_enum_from_enum(&self) {
        let test_subject = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 28")));
        let arg = test_subject.get_enum("arg".to_owned());
        assert_eq!("TEST_VALUE".to_owned(), arg.value.to_string());
    }

    pub fn test_enum_with_default_value(&self) {
        let test_subject = FragmentVariables::empty;
        let arg = test_subject.get_enum("arg".to_owned(), TestEnum::test_value);
        assert_eq!("TEST_VALUE".to_owned(), arg.value.to_string());
    }

    pub fn test_enum_from_string(&self) {
        let test_subject = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 42")));
        let arg = test_subject.get_enum("arg".to_owned());
        assert_eq!("TEST_VALUE".to_owned(), arg.value.to_string());
    }

    pub fn test_enum_throws_from_delegate(&self) {
        let test_subject = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 49")));
        let exception = todo!("translate CallExpression at Kotlin line 51");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 57") == true);
    }

    pub fn test_validate_enum_invalid_string(&self) {
        let test_subject = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 66")));
        let exception = todo!("translate CallExpression at Kotlin line 68");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 73") == true);
    }

    pub fn test_default_values(&self) {
        let test_subject = FragmentVariables::empty;
        let arg: FragmentVariable<Option<String>> = test_subject["arg".to_owned()];
        assert_eq!("default value".to_owned(), arg.value.to_string());
    }

    pub fn test_default_values_using_get_operator(&self) {
        let test_subject = FragmentVariables::empty;
        let arg: FragmentVariable<Option<String>> = test_subject["arg".to_owned()];
        assert_eq!("default value".to_owned(), arg.value.to_string());
    }

    pub fn test_inner_map_allocation(&self) {
        let fragment_variables = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 97")));
        assert_eq!("testValue".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 98"));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentVariablesTest_TestEnum {
    TEST_VALUE
}
