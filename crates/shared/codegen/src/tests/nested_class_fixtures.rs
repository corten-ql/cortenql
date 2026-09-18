// Draft only. Source core/shared/codegen/src/test/kotlin/actualspkg/NestedClassFixtures.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Outer {

}

pub trait Outer_Inner {

}

// Kotlin line 7
pub trait IA_1 {

}

pub trait IA_1_IA_2 {

}

// Kotlin line 11
pub trait IB_1 {

}

pub trait IB_1_IB_2 {

}

// Kotlin line 15
pub trait IC_1 {

}

pub trait IC_1_IC_2 {

}

// Kotlin line 19
pub trait ID_1 {

}

pub trait ID_1_ID_2 {

}

// Kotlin line 23
pub trait InterfaceWithDefaults1 {
    fn f(&self) -> i32 { 1 }
}

// Kotlin line 27
pub trait InterfaceWithDefaults2 {
    fn g(&self) -> i32 { 2 }
}

// Kotlin line 31
pub struct AOuter {
    pub inner: AInner,
}

impl AOuter {
    pub fn new(inner: AInner) -> Self {
        Self { inner }
    }
}

pub struct AOuter_AInner {

}

impl AOuter_AInner {
    pub fn new() -> Self {
        Self {  }
    }
}
