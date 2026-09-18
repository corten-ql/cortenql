// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/EnumTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct EnumTypeBuilder {
    pub name: String,
    pub values: Inferred,
}

impl EnumTypeBuilder {
    pub fn new(name: String) -> Self {
        Self { name, values: vec![] }
    }

    pub fn add_value(&self, value: EnumValueBuilder) -> EnumTypeBuilder { todo!("translate CallExpression at Kotlin line 13") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> EnumTypeBuilder { todo!("translate CallExpression at Kotlin line 19") }

    pub fn description(&self, description: Option<String>) -> EnumTypeBuilder { todo!("translate CallExpression at Kotlin line 24") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> EnumTypeBuilder { todo!("translate CallExpression at Kotlin line 29") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> EnumTypeBuilder { todo!("translate CallExpression at Kotlin line 37") }
}
