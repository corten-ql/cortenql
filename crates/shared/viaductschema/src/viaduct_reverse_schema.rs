// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/ViaductReverseSchema.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait ViaductReverseSchema {
    fn schema(&self) -> ViaductSchema;
    fn inbound_defs(&self, target: Def) -> Vec<Def>;
    fn inbound_fields(&self, target: Def) -> Vec<Field>;
    fn inbound_field_args(&self, target: Def) -> Vec<FieldArg>;
    fn inbound_directive_args(&self, target: Def) -> Vec<DirectiveArg>;
    fn inbound_type_defs(&self, target: Def) -> Vec<TypeDef>;
    fn referencing_top_level_defs(&self, target: TopLevelDef) -> Vec<TopLevelDef>;
}

pub struct ViaductReverseSchema_Companion {

}

impl ViaductReverseSchema_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from(&self, schema: ViaductSchema) -> ViaductReverseSchema { DefaultViaductReverseSchema::new(schema) }
}
