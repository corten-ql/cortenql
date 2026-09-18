// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/SyntheticBridgeTest.kt
use std::collections::{HashMap, HashSet};
use crate::class_diff::ClassDiff;
use crate::names::JavaName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 24
pub struct Impl {

}

impl Impl {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn read(&self) -> String { "a".to_owned() }

    pub fn write(&self, t: String) -> bool { true }
}

// Kotlin line 30
pub struct CovariantImpl {

}

impl CovariantImpl {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn read(&self) -> String { "a".to_owned() }
}

// Kotlin line 34
pub const ACTUAL_PKG: &'static str = "actuals";

// Kotlin line 36
pub struct SyntheticBridgeTest {

}

impl SyntheticBridgeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generates_bridge_methods(&self) {
        Fixture::new()::todo!("translate CallExpression at Kotlin line 165");
    }

    pub fn matches_expected(&self) {
        Fixture::new()::todo!("translate CallExpression at Kotlin line 179");
    }

    pub fn methods_can_be_invoked(&self) {
        Fixture::new()::todo!("translate CallExpression at Kotlin line 194");
    }
}

pub struct SyntheticBridgeTest_Fixture {
    pub builders: Inferred,
    pub impl_: Class<KotlinAny>,
    pub read: Option<Method>,
    pub read_bridge: Option<Method>,
    pub write: Option<Method>,
    pub write_bridge: Option<Method>,
    pub covariant_impl: Class<KotlinAny>,
    pub covariant_read: Option<Method>,
    pub covariant_read_bridge: Option<Method>,
    pub object_read_impl: Class<KotlinAny>,
    pub object_read: Option<Method>,
    pub object_read_bridge: Option<Method>,
    pub pool: ClassPool,
}

impl SyntheticBridgeTest_Fixture {
    pub fn new() -> Self {
        Self { builders: KmClassFilesBuilder::new(), impl_: todo!("derive property at Kotlin line 40"), read: todo!("derive property at Kotlin line 41"), read_bridge: todo!("derive property at Kotlin line 42"), write: todo!("derive property at Kotlin line 43"), write_bridge: todo!("derive property at Kotlin line 44"), covariant_impl: todo!("derive property at Kotlin line 45"), covariant_read: todo!("derive property at Kotlin line 46"), covariant_read_bridge: todo!("derive property at Kotlin line 47"), object_read_impl: todo!("derive property at Kotlin line 48"), object_read: todo!("derive property at Kotlin line 49"), object_read_bridge: todo!("derive property at Kotlin line 50"), pool: todo!("derive property at Kotlin line 52") }
    }

    fn has_bridge_flags(&self, m: Method) -> bool { (todo!("translate BinaryExpression at Kotlin line 160")) != 0 }
}
