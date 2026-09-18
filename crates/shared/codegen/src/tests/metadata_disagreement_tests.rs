// Draft only. Source core/shared/codegen/src/test/kotlin/actualspkg/MetadataDisagreementTests.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct MetadataDisagreementTests {

}

impl MetadataDisagreementTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MetadataDisagreementTests_Modality {

}

impl MetadataDisagreementTests_Modality {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait MetadataDisagreementTests_Namess {

}

pub struct MetadataDisagreementTests_Constructors {
    pub a: Option<i32>,
}

impl MetadataDisagreementTests_Constructors {
    pub fn new(a: Option<i32>) -> Self {
        Self { a }
    }
}

pub struct MetadataDisagreementTests_Functions {

}

impl MetadataDisagreementTests_Functions {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn f1(&self, a: String) { todo!("missing body at Kotlin line 19") }

    pub fn f2(&self) -> i64 { todo!("missing body at Kotlin line 21") }

    pub fn f3(&self) { todo!("missing body at Kotlin line 23") }
}

pub struct MetadataDisagreementTests_Properties {
    pub p1: String,
    p2: i32,
    p3: i32,
}

impl MetadataDisagreementTests_Properties {
    pub fn new(p1: String) -> Self {
        Self { p1, p2: 1, p3: 2 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataDisagreementTests_EnumEntries {
    A,
    C
}
