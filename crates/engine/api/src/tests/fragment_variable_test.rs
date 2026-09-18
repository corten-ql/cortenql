// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/fragment/FragmentVariableTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct FragmentVariableTest {

}

impl FragmentVariableTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_number(&self) {
        let arg = FragmentVariable::new("someNumberArg".to_owned(), 123);
        assert_eq!(format!("\{}", some_number_arg), arg.to_string());
        assert_eq!("123".to_owned(), arg.value.to_string());
    }

    pub fn test_string(&self) {
        let arg = FragmentVariable::new("someArg".to_owned(), "my string".to_owned());
        assert_eq!(format!("\{}", some_arg), arg.to_string());
        assert_eq!("my string".to_owned(), arg.value);
    }

    pub fn test_enum(&self) {
        let arg = FragmentVariable::new("someEnumArg".to_owned(), TestEnum::test_value);
        assert_eq!(format!("\{}", some_enum_arg), arg.to_string());
        assert_eq!("TEST_VALUE".to_owned(), arg.value.to_string());
    }

    pub fn test_validate_enum(&self) {
        let arg = FragmentVariable::new("someEnumArg".to_owned(), "TEST_VALUE".to_owned())::validate_enum();
        assert_eq!(format!("\{}", some_enum_arg), arg.to_string());
        assert_eq!("TEST_VALUE".to_owned(), arg.value.to_string());
    }

    pub fn test_validate_enum_null(&self) {
        let arg = FragmentVariable::new("someEnumArg".to_owned(), None)::validate_enum();
        assert_eq!(format!("\{}", some_enum_arg), arg.to_string());
        assert_eq!("null".to_owned(), arg.value.to_string());
    }

    pub fn test_validate_enum_invalid_string(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 50");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 55") == true);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentVariableTest_TestEnum {
    TEST_VALUE
}
