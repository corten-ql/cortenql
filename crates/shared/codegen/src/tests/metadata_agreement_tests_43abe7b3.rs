// Draft only. Source core/shared/codegen/src/test/kotlin/expectedspkg/MetadataAgreementTests.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct MetadataAgreementTests {

}

impl MetadataAgreementTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MetadataAgreementTests_EmptyClass {

}

impl MetadataAgreementTests_EmptyClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MetadataAgreementTests_WithCtors {
    pub foo: i32,
}

impl MetadataAgreementTests_WithCtors {
    pub fn new(foo: i32) -> Self {
        Self { foo }
    }
}

pub struct MetadataAgreementTests_WithProperties {
    pub p1: i64,
    pub p2: Option<String>,
    p3: Option<WithFunctions>,
    pub p4: i16,
}

impl MetadataAgreementTests_WithProperties {
    pub fn new() -> Self {
        Self { p1: 0i64, p2: todo!("derive property at Kotlin line 19"), p3: None, p4: 2 }
    }
}

pub trait MetadataAgreementTests_WithFunctions {
    fn m1(&self) -> i32;
    fn m1(&self, a1: i32) -> Option<i32> { 3 }
    async fn m1(&self, a1: i32, a2: Option<String>, a3: Option<i64>) -> i32;
    fn m1(&self, a1: Option<WithFunctions>) -> i32;
    fn m2(&self) -> Option<WithProperties>;
}

pub trait MetadataAgreementTests_NestedClasses {

}

pub struct MetadataAgreementTests_NestedClasses_EmptyClass {

}

impl MetadataAgreementTests_NestedClasses_EmptyClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait MetadataAgreementTests_NestedClasses_EmptyInterface {

}

pub trait MetadataAgreementTests_NestedClasses_AnnotatedInterface {
    fn m1(&self) -> i32;
    fn m2(&self, a1: i32) -> i32;
}

pub struct MetadataAgreementTests_NestedClasses_AnnotatedInterface_DoubleNestedEmptyClass {

}

impl MetadataAgreementTests_NestedClasses_AnnotatedInterface_DoubleNestedEmptyClass {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetadataAgreementTests_DataClass {
    pub a1: WithProperties,
    pub a2: i32,
    pub a3: Option<i64>,
    a4: Option<WithFunctions>,
    pub p1: Option<String>,
}

impl MetadataAgreementTests_DataClass {
    pub fn new(a1: WithProperties, a2: i32, a3: Option<i64>, a4: Option<WithFunctions>) -> Self {
        Self { a1, a2, a3, a4, p1: None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataAgreementTests_EnumClass {
    A,
    B
}
