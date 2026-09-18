// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/AccessorFormTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct AccessorFormTest {

}

impl AccessorFormTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn each_accessor_form_keeps_its_suffix_fetch_method_and_nullability(&self) {
        assert_eq!("OrThrow".to_owned(), AccessorForm::strict::suffix);
        assert_eq!("getStrictInternal".to_owned(), AccessorForm::strict::fetch_method);
        assert_false(AccessorForm::strict::nullable);
        assert_eq!("".to_owned(), AccessorForm::soft::suffix);
        assert_eq!("getSoftInternal".to_owned(), AccessorForm::soft::fetch_method);
        assert!(AccessorForm::soft::nullable);
    }

    pub fn a_field_has_exactly_two_accessor_forms(&self) {
        assert_eq!(vec!["OrThrow".to_owned(), "".to_owned()], AccessorForm::entries::todo!("translate CallExpression at Kotlin line 22"));
    }
}
