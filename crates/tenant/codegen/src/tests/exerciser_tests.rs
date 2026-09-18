// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserTests.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::type_::Type;
use vd_tenant_api::grt::GRT;
use vd_shared_codegen::names::JavaName;
use crate::tests::viaduct_input_type::ViaductInputType;

// Kotlin line 10
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmptyEnum {

}

// Kotlin line 12
pub struct EmptyInput {

}

impl EmptyInput {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        return (other != None && todo!("translate IsExpression at Kotlin line 14"));
    }

    pub fn hash_code(&self) -> i32 { 1749018273 }

    pub fn copy(&self) -> Inferred { self }
}

// Kotlin line 22
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimpleEnum {
    A,
    B,
    C
}

pub struct SimpleEnum_Reflection {
    pub name: String,
    pub kcls: KClass<SimpleEnum>,
}

impl SimpleEnum_Reflection {
    pub fn new() -> Self {
        Self { name: "SimpleEnum".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 29") }
    }
}

// Kotlin line 33
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleInput {
    pub a: Option<String>,
    pub b: Option<i32>,
}

impl SimpleInput {
    pub fn new(a: Option<String>, b: Option<i32>) -> Self {
        Self { a, b }
    }
}

// Kotlin line 40
#[derive(Debug, Clone, PartialEq)]
pub struct LargerInput {
    pub a: Option<String>,
    pub b: f64,
    pub c: Option<String>,
    pub d: Option<i32>,
    pub e: Option<String>,
    pub m: SimpleEnum,
    pub n: Option<SimpleInput>,
    pub o: Option<Vec<Option<SimpleInput>>>,
    pub p: Option<Vec<i32>>,
}

impl LargerInput {
    pub fn new(a: Option<String>, b: f64, c: Option<String>, d: Option<i32>, e: Option<String>, m: SimpleEnum, n: Option<SimpleInput>, o: Option<Vec<Option<SimpleInput>>>, p: Option<Vec<i32>>) -> Self {
        Self { a, b, c, d, e, m, n, o, p }
    }
}

// Kotlin line 61
pub struct ExerciserTests {

}

impl ExerciserTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ExerciserTests_Companion {
    pub pkg: Inferred,
}

impl ExerciserTests_Companion {
    pub fn new() -> Self {
        Self { pkg: JavaName::new("viaduct.tenant.codegen.bytecode.exercise".to_owned()) }
    }
}
