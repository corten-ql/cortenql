// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/NoopSchemaFilter.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::filtered_schema::SchemaFilter;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 7
pub struct NoopSchemaFilter {

}

impl NoopSchemaFilter {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn include_type_def(&self, type_def: TypeDef) -> bool { true }

    pub fn include_field(&self, field: Field) -> bool { true }

    pub fn include_enum_value(&self, enum_value: EnumValue) -> bool { true }

    pub fn include_super(&self, record: OutputRecord, super_interface: Interface) -> bool { true }
}
