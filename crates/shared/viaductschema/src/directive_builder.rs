// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/DirectiveBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct DirectiveBuilder {
    pub name: String,
    pub arguments: Inferred,
    pub locations: Inferred,
    pub repeatable: bool,
}

impl DirectiveBuilder {
    pub fn new(name: String) -> Self {
        Self { name, arguments: vec![], locations: linked_set_of(), repeatable: false }
    }

    pub fn add_argument(&self, argument: ArgumentBuilder) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 15") }

    pub fn add_location(&self, location: Location) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 21") }

    pub fn repeatable(&self, repeatable: bool) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 26") }

    pub fn description(&self, description: Option<String>) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 31") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 36") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> DirectiveBuilder { todo!("translate CallExpression at Kotlin line 44") }
}
