// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/ParentSuppliedValueTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct ParentSuppliedValueTest {
    type_: Inferred,
}

impl ParentSuppliedValueTest {
    pub fn new() -> Self {
        Self { type_: GraphQLObjectType::new_object()::name("Listing".to_owned())::build() }
    }

    pub fn stores_the_value_and_the_supplied_fields_check(&self) {
        let inner = todo!("translate ObjectLiteralExpression at Kotlin line 16");
        let wrapper = todo!("translate CallExpression at Kotlin line 17");
        assert_same(inner, wrapper.value);
        assert!(wrapper.is_supplied(self.type_, "title".to_owned()));
        assert_false(wrapper.is_supplied(self.type_, "status".to_owned()));
    }

    pub fn stores_null_value(&self) {
        assert_null(todo!("translate CallExpression at Kotlin line 26").value);
    }

    pub fn throws_when_wrapping_another_parent_supplied_value(&self) {
        todo!("translate CallExpression at Kotlin line 31");
    }

    pub fn throws_when_wrapping_a_parent_managed_value(&self) {
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn throws_when_wrapping_a_standard_resolution_value(&self) {
        todo!("translate CallExpression at Kotlin line 45");
    }
}
