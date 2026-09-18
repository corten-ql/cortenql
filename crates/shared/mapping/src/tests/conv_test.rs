// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/ConvTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 15
pub struct ConvTest {
    int_to_string: Inferred,
    plus_one: Inferred,
}

impl ConvTest {
    pub fn new() -> Self {
        Self { int_to_string: Conv::new(todo!("translate LambdaExpression at Kotlin line 16"), todo!("translate LambdaExpression at Kotlin line 16")), plus_one: Conv::new(todo!("translate LambdaExpression at Kotlin line 17"), todo!("translate LambdaExpression at Kotlin line 17")) }
    }

    pub fn identity(&self) { todo!("translate CallExpression at Kotlin line 21") }

    pub fn identity_referential_equality(&self) {
        assert_same(Conv::identity(), Conv::identity());
    }

    pub fn identity_inverse_returns_self(&self) {
        let conv = Conv::identity();
        assert_same(conv, conv.inverse());
    }

    pub fn impl_invoke(&self) { todo!("translate CallExpression at Kotlin line 52") }

    pub fn impl_equality(&self) { todo!("translate CallExpression at Kotlin line 60") }

    pub fn impl_invert(&self) { todo!("translate CallExpression at Kotlin line 80") }

    pub fn impl_inverse_invoke(&self) { todo!("translate CallExpression at Kotlin line 88") }

    pub fn impl_inverse_invert(&self) { todo!("translate CallExpression at Kotlin line 96") }

    pub fn impl_double_inverse_equals_original(&self) {
        assert_eq!(self.int_to_string, self.int_to_string.inverse().inverse());
    }

    pub fn impl_and_then_conv(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn and_then_equality(&self) { todo!("translate CallExpression at Kotlin line 116") }

    pub fn impl_infix_and_then_conv(&self) { todo!("translate CallExpression at Kotlin line 130") }

    pub fn impl_and_then_functions(&self) { todo!("translate CallExpression at Kotlin line 137") }

    pub fn impl_compose_conv(&self) { todo!("translate CallExpression at Kotlin line 147") }

    pub fn impl_to_string(&self) { todo!("translate CallExpression at Kotlin line 156") }
}
