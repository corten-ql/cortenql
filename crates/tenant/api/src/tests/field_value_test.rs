// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/FieldValueTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct FieldValueTest {

}

impl FieldValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_of_value(&self) {
        let fv = FieldValue::of_value(5);
        assert_eq!(5, fv.get());
        assert_false(fv.is_error);
    }

    pub fn test_of_error(&self) {
        let error = Exception::new("Error msg".to_owned());
        let fv = FieldValue::of_error(error);
        let thrown = todo!("translate CallExpression at Kotlin line 21");
        assert_eq!(error, thrown);
        assert!(fv.is_error);
    }
}
