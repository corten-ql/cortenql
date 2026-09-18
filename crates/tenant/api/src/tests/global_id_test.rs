// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/globalid/GlobalIDTest.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::composite_output::CompositeOutput;
use crate::node_object::NodeObject;

// Kotlin line 12
pub struct GlobalIDTest {

}

impl GlobalIDTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn equals_returns_true_for_same_type_and_internal_id(&self) {
        let foo_id1 = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 21")), "123".to_owned());
        let foo_id2 = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 22")), "123".to_owned());
        assert_eq!(foo_id1, foo_id2);
    }

    pub fn equals_returns_false_for_different_types(&self) {
        let foo_id = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 28")), "123".to_owned());
        let bar_id = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 29")), "123".to_owned());
        assert_false(foo_id.equals(bar_id));
    }

    pub fn equals_returns_false_for_different_internal_i_ds(&self) {
        let foo_id1 = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 35")), "123".to_owned());
        let foo_id2 = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 36")), "456".to_owned());
        assert_not_equals(foo_id1, foo_id2);
    }

    pub fn equals_returns_false_when_comparing_with_non_global_id_instance(&self) {
        let foo_id = GlobalID::new(Type::companion::of_class(todo!("translate ClassLiteralExpression at Kotlin line 42")), "123".to_owned());
        let some_id = "Some String".to_owned();
        assert_false(foo_id.equals(some_id));
    }

    pub fn throws_exception_when_type_is_not_a_concrete_node_object(&self) {
        todo!("translate CallExpression at Kotlin line 49");
    }
}

pub struct GlobalIDTest_Foo {

}

impl GlobalIDTest_Foo {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GlobalIDTest_Bar {

}

impl GlobalIDTest_Bar {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GlobalIDTest_NotNode {

}

impl GlobalIDTest_NotNode {
    pub fn new() -> Self {
        Self {  }
    }
}
