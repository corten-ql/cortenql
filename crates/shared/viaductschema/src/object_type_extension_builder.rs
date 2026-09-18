// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ObjectTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ObjectTypeExtensionBuilder {
    pub name: String,
    pub interfaces: Inferred,
    pub fields: Inferred,
}

impl ObjectTypeExtensionBuilder {
    pub fn new(name: String) -> Self {
        Self { name, interfaces: vec![], fields: vec![] }
    }

    pub fn add_interface(&self, interface_type_name: String) -> ObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 13") }

    pub fn add_field(&self, field: OutputFieldBuilder) -> ObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 18") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> ObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 24") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> ObjectTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 29") }
}
