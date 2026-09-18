// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/UnionTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct UnionTypeExtensionBuilder {
    pub name: String,
    pub members: Inferred,
}

impl UnionTypeExtensionBuilder {
    pub fn new(name: String) -> Self {
        Self { name, members: vec![] }
    }

    pub fn add_member(&self, object_type_name: String) -> UnionTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 12") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> UnionTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 17") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> UnionTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 22") }
}
