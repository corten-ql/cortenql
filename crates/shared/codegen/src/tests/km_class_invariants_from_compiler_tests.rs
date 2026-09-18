// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/KmClassInvariantsFromCompilerTests.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 10
pub struct KmClassInvariantsFromCompilerTests {
    pub km_class: KmClass,
}

impl KmClassInvariantsFromCompilerTests {
    pub fn new() -> Self {
        Self { km_class: todo!("derive property at Kotlin line 14") }
    }

    pub fn check_invariants(&self, c: KClass<KotlinAny>, o: Option<KClass<KotlinAny>>) -> FailureCollector {
        let check = FailureCollector::new();
        check_km_class_invariants(todo!("translate SafeQualifiedExpression at Kotlin line 24"), c.km_class, check);
        return check;
    }

    pub fn test_simple_interface(&self) {
        check_invariants(todo!("translate ClassLiteralExpression at Kotlin line 30")).assert_empty_multiline("SimpleInterface should be empty".to_owned());
    }

    pub fn test_simple_enum(&self) {
        check_invariants(todo!("translate ClassLiteralExpression at Kotlin line 35")).assert_empty_multiline("SimpleEnum should be empty".to_owned());
    }

    pub fn test_simple_enum_two(&self) {
        check_invariants(todo!("translate ClassLiteralExpression at Kotlin line 40")).assert_empty_multiline("SimpleEnumTwo should be empty".to_owned());
    }

    pub fn test_simple_nested_class(&self) {
        check_invariants(todo!("translate ClassLiteralExpression at Kotlin line 45")).assert_empty_multiline("SimpleNestedClass should be empty".to_owned());
    }

    pub fn test_simple_private_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 52");
    }

    pub fn test_simple_sealed_interface(&self) {
        todo!("translate BinaryExpression at Kotlin line 57");
    }

    pub fn test_simple_open(&self) {
        todo!("translate BinaryExpression at Kotlin line 62");
    }

    pub fn test_simple_fun_interface(&self) {
        todo!("translate BinaryExpression at Kotlin line 67");
    }

    pub fn test_simple_inline_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 72");
    }

    pub fn test_simple_generic_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 77");
    }

    pub fn test_simple_nested_enum(&self) {
        todo!("translate BinaryExpression at Kotlin line 84");
    }

    pub fn test_missing_outer_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 89");
    }

    pub fn test_wrong_outer_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 94");
    }

    pub fn test_simple_inner_class(&self) {
        todo!("translate BinaryExpression at Kotlin line 99");
    }

    pub fn test_double_nested_class(&self) {
        check_invariants(todo!("translate ClassLiteralExpression at Kotlin line 104"), todo!("translate ClassLiteralExpression at Kotlin line 104")).assert_empty_multiline("C2.I.DoubleNestedClass and C2.I should be empty".to_owned());
    }
}

// Kotlin line 108
pub trait SimpleInterface {

}

// Kotlin line 110
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimpleEnum {

}

// Kotlin line 112
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimpleEnumTwo {
    ONE,
    TWO
}

// Kotlin line 114
pub trait I1 {

}

pub struct I1_SimpleNestedClass {

}

impl I1_SimpleNestedClass {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum I1_SimpleNestedEnum {

}

// Kotlin line 120
pub struct SimplePrivateClass {

}

impl SimplePrivateClass {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 122
pub trait SimpleSealedInterface {

}

// Kotlin line 124
pub struct Foo {

}

impl Foo {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 126
pub struct SimpleOpenClass {

}

impl SimpleOpenClass {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 128
pub trait SimpleFunInterface {
    fn invoke(&self);
}

// Kotlin line 132
pub struct SimpleInlineClass {
    pub i: i32,
}

impl SimpleInlineClass {
    pub fn new(i: i32) -> Self {
        Self { i }
    }
}

// Kotlin line 137
pub struct SimpleGenericClass<T> {

}

impl<T> SimpleGenericClass<T> {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 139
pub struct C2 {

}

impl C2 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct C2_SimpleInnerClass {

}

impl C2_SimpleInnerClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait C2_I {

}

pub struct C2_I_DoubleNestedClass {

}

impl C2_I_DoubleNestedClass {
    pub fn new() -> Self {
        Self {  }
    }
}
