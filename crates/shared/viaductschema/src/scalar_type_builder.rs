// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ScalarTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct ScalarTypeBuilder {
    pub name: String,
}

impl ScalarTypeBuilder {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> ScalarTypeBuilder { todo!("translate CallExpression at Kotlin line 11") }

    pub fn description(&self, description: Option<String>) -> ScalarTypeBuilder { todo!("translate CallExpression at Kotlin line 16") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> ScalarTypeBuilder { todo!("translate CallExpression at Kotlin line 21") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> ScalarTypeBuilder { todo!("translate CallExpression at Kotlin line 29") }
}
