// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/StandardResolutionValueTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct StandardResolutionValueTest {

}

impl StandardResolutionValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn stores_non_null_value(&self) {
        let inner = todo!("translate ObjectLiteralExpression at Kotlin line 12");
        let wrapper = StandardResolutionValue::new(inner);
        assert_same(inner, wrapper.value);
    }

    pub fn stores_null_value(&self) {
        let wrapper = StandardResolutionValue::new(None);
        assert_null(wrapper.value);
    }

    pub fn throws_when_wrapping_another_standard_resolution_value(&self) {
        let inner = StandardResolutionValue::new("x".to_owned());
        todo!("translate CallExpression at Kotlin line 26");
    }

    pub fn throws_when_wrapping_a_parent_managed_value(&self) {
        let inner = ParentManagedValue::new("x".to_owned());
        todo!("translate CallExpression at Kotlin line 34");
    }

    pub fn is_accessible_when_boxed_as_any(&self) {
        let boxed: KotlinAny = StandardResolutionValue::new("test".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 45"));
        assert_same("test".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 46")).value);
    }
}
