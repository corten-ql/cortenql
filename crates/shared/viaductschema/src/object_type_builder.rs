// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ObjectTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct ObjectTypeBuilder {
    pub name: String,
    pub interfaces: Inferred,
    pub fields: Inferred,
}

impl ObjectTypeBuilder {
    pub fn new(name: String) -> Self {
        Self { name, interfaces: vec![], fields: vec![] }
    }

    pub fn add_interface(&self, interface_type_name: String) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 14") }

    pub fn add_field(&self, field: OutputFieldBuilder) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 19") }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 25") }

    pub fn description(&self, description: Option<String>) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 30") }

    pub fn source_location(&self, source_location: Option<SourceLocation>) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 35") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> ObjectTypeBuilder { todo!("translate CallExpression at Kotlin line 43") }
}
