// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/bootstrap/test/grts/TestNode.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::node_object::NodeObject;

// Kotlin line 6
pub struct TestNode {

}

impl TestNode {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct TestNode_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl TestNode_Reflection {
    pub fn new() -> Self {
        Self { name: "TestNode".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 9") }
    }
}

// Kotlin line 13
pub struct TestBatchNode {

}

impl TestBatchNode {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct TestBatchNode_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl TestBatchNode_Reflection {
    pub fn new() -> Self {
        Self { name: "TestBatchNode".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 16") }
    }
}
