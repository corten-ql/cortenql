// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ScalarTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ScalarTypeExtensionBuilder {
    pub name: String,
}

impl ScalarTypeExtensionBuilder {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> ScalarTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 10") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> ScalarTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 15") }
}
