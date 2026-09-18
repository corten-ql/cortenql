// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/UnionTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct UnionTypeBuilder {
    pub name: String,
    pub members: Inferred,
}

impl UnionTypeBuilder {
    pub fn new(name: String) -> Self {
        Self { name, members: vec![] }
    }

    pub fn add_member(&self, object_type_name: String) -> UnionTypeBuilder { todo!("translate CallExpression at Kotlin line 13") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> UnionTypeBuilder { todo!("translate CallExpression at Kotlin line 18") }

    pub fn description(&self, description: Option<String>) -> UnionTypeBuilder { todo!("translate CallExpression at Kotlin line 23") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> UnionTypeBuilder { todo!("translate CallExpression at Kotlin line 28") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> UnionTypeBuilder { todo!("translate CallExpression at Kotlin line 36") }
}
