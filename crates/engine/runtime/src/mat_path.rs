// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/MatPath.kt
use std::collections::{HashMap, HashSet};
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct MatPath {
    pub root_type: GraphQLObjectType,
    pub segments: Vec<Segment>,
    pub terminal_type: GraphQLObjectType,
}

impl MatPath {
    pub fn new(root_type: GraphQLObjectType, segments: Vec<Segment>) -> Self {
        Self { root_type, segments, terminal_type: todo!("derive property at Kotlin line 34") }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatPath_Segment {
    pub type_: GraphQLObjectType,
    pub key: Key,
    pub indices: Vec<i32>,
}

impl MatPath_Segment {
    pub fn new(type_: GraphQLObjectType, key: Key, indices: Vec<i32>) -> Self {
        Self { type_, key, indices }
    }
}
