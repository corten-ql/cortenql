// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/bootstrap/NodeAPIData.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct NodeAPIData {
    pub resolver_class: String,
    pub resolver_base_class: String,
}

impl NodeAPIData {
    pub fn new(resolver_class: String, resolver_base_class: String) -> Self {
        Self { resolver_class, resolver_base_class }
    }
}

// Kotlin line 8
pub fn to_node_api_data(receiver: HashMap<String, Option<KotlinAny>>) -> NodeAPIData { NodeAPIData::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 11"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 12")) }
