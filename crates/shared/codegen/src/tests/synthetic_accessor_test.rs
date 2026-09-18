// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/SyntheticAccessorTest.kt
use std::collections::{HashMap, HashSet};
use crate::class_diff::ClassDiff;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 24
pub struct Outer {
    pub a: i32,
    pub b: Option<i32>,
}

impl Outer {
    pub fn new(a: i32, b: Option<i32>) -> Self {
        Self { a, b }
    }
}

pub struct Outer_Inner {

}

impl Outer_Inner {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build(&self) -> Outer { Outer::new(1, None) }
}

// Kotlin line 35
pub const ACTUAL_PKG: &'static str = "actual";

// Kotlin line 37
pub struct SyntheticAccessorTest {

}

impl SyntheticAccessorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generates_synth_accessors(&self) {
        let cls = Fixture::new()::outer;
        assert_not_null(cls.declared_constructors.todo!("translate CallExpression at Kotlin line 96"));
    }

    pub fn matches_expected(&self) {
        Fixture::new()::todo!("translate CallExpression at Kotlin line 106");
    }

    pub fn accessors_can_be_invoked(&self) {
        let outer_cls = Fixture::new()::outer;
        let inner_cls = outer_cls.classes.first();
        let inner = inner_cls.get_declared_constructor().new_instance();
        let outer = inner_cls.get_method("build".to_owned()).invoke(inner);
        assert!(outer_cls.is_instance(outer));
    }
}

pub struct SyntheticAccessorTest_Fixture {
    pub builders: Inferred,
    pub outer: Class<KotlinAny>,
    pub pool: ClassPool,
}

impl SyntheticAccessorTest_Fixture {
    pub fn new() -> Self {
        Self { builders: KmClassFilesBuilder::new(), outer: todo!("derive property at Kotlin line 41"), pool: todo!("derive property at Kotlin line 42") }
    }
}
