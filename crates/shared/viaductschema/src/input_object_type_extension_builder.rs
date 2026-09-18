// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/InputObjectTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct InputObjectTypeExtensionBuilder {
    pub name: String,
    pub fields: Inferred,
}

impl InputObjectTypeExtensionBuilder {
    pub fn new(name: String) -> Self {
        Self { name, fields: vec![] }
    }

    pub fn add_field(&self, field: InputFieldBuilder) -> InputObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 12") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> InputObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 18") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> InputObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 23") }
}
