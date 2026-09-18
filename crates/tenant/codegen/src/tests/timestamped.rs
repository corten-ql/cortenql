// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Timestamped.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait Timestamped {
    fn get_created_at_or_throw(&self, alias: Option<String>) -> String;
    fn get_created_at_or_throw(&self) -> String;
    fn get_created_at(&self, alias: Option<String>) -> Option<String>;
    fn get_created_at(&self) -> Option<String>;
    fn get_updated_at_or_throw(&self, alias: Option<String>) -> Option<String>;
    fn get_updated_at_or_throw(&self) -> Option<String>;
    fn get_updated_at(&self, alias: Option<String>) -> Option<String>;
    fn get_updated_at(&self) -> Option<String>;
}

pub struct Timestamped_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Timestamped_Reflection {
    pub fn new() -> Self {
        Self { name: "Timestamped".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 20") }
    }
}

pub struct Timestamped_Fields {
    pub typename: Field<Timestamped>,
    pub created_at: Field<Timestamped>,
    pub updated_at: Field<Timestamped>,
}

impl Timestamped_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.timestamped.reflection), created_at: viaduct.api.internal.FieldImpl::new("createdAt".to_owned(), viaduct.api.grts.timestamped.reflection), updated_at: viaduct.api.internal.FieldImpl::new("updatedAt".to_owned(), viaduct.api.grts.timestamped.reflection) }
    }
}
