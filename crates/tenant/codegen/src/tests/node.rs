// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Node.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait Node {
    fn get_id_or_throw(&self, alias: Option<String>) -> GlobalID<Node>;
    fn get_id_or_throw(&self) -> GlobalID<Node>;
    fn get_id(&self, alias: Option<String>) -> Option<GlobalID<Node>>;
    fn get_id(&self) -> Option<GlobalID<Node>>;
}

pub struct Node_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Node_Reflection {
    pub fn new() -> Self {
        Self { name: "Node".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 15") }
    }
}

pub struct Node_Fields {
    pub typename: Field<Node>,
    pub id: Field<Node>,
}

impl Node_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.node.reflection), id: viaduct.api.internal.FieldImpl::new("id".to_owned(), viaduct.api.grts.node.reflection) }
    }
}
