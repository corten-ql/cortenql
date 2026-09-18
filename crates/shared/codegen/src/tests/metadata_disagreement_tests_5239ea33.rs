// Draft only. Source core/shared/codegen/src/test/kotlin/expectedspkg/MetadataDisagreementTests.kt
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

pub trait MetadataDisagreementTests_Names {

}

pub struct MetadataDisagreementTests_Constructors {
    pub a: i32,
}

impl MetadataDisagreementTests_Constructors {
    pub fn new(a: i32) -> Self {
        Self { a }
    }
}

pub struct MetadataDisagreementTests_Functions {

}

impl MetadataDisagreementTests_Functions {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn f1(&self, a: String) {

    }

    pub fn f2(&self) -> i32 { todo!("missing body at Kotlin line 20") }

    pub fn f3(&self) { todo!("missing body at Kotlin line 22") }
}

pub struct MetadataDisagreementTests_Properties {
    pub p1: String,
    pub p2: i32,
    p3: Option<i32>,
}

impl MetadataDisagreementTests_Properties {
    pub fn new(p1: String) -> Self {
        Self { p1, p2: 1, p3: 2 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataDisagreementTests_EnumEntries {
    A,
    B
}

pub struct MetadataDisagreementTests_ExtraNestedClass {

}

impl MetadataDisagreementTests_ExtraNestedClass {
    pub fn new() -> Self {
        Self {  }
    }
}
