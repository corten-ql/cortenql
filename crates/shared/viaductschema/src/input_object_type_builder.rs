// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/InputObjectTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct InputObjectTypeBuilder {
    pub name: String,
    pub fields: Inferred,
}

impl InputObjectTypeBuilder {
    pub fn new(name: String) -> Self {
        Self { name, fields: vec![] }
    }

    pub fn add_field(&self, field: InputFieldBuilder) -> InputObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 13") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> InputObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 19") }

    pub fn description(&self, description: Option<String>) -> InputObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 24") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> InputObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 29") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> InputObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 37") }
}
