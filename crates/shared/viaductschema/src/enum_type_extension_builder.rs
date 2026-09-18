// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/EnumTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct EnumTypeExtensionBuilder {
    pub name: String,
    pub values: Inferred,
}

impl EnumTypeExtensionBuilder {
    pub fn new(name: String) -> Self {
        Self { name, values: vec![] }
    }

    pub fn add_value(&self, value: EnumValueBuilder) -> EnumTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 12") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> EnumTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 18") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> EnumTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 23") }
}
