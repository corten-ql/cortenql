// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/DefaultViaductReverseSchema.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct DefaultViaductReverseSchema {
    pub schema: ViaductSchema,
    index: IdentityHashMap<Def, HashSet<Def>>,
}

impl DefaultViaductReverseSchema {
    pub fn new(schema: ViaductSchema) -> Self {
        Self { schema, index: todo!("derive property at Kotlin line 13") }
    }

    pub fn inbound_defs(&self, target: Def) -> Vec<Def> {
        require_belongs_to_schema(target);
        return self.index[target].unwrap_or_else(|| HashSet::new());
    }

    pub fn inbound_fields(&self, target: Def) -> Vec<Field> { inbound_defs(target).filter_is_instance() }

    pub fn inbound_field_args(&self, target: Def) -> Vec<FieldArg> { inbound_defs(target).filter_is_instance() }

    pub fn inbound_directive_args(&self, target: Def) -> Vec<DirectiveArg> { inbound_defs(target).filter_is_instance() }

    pub fn inbound_type_defs(&self, target: Def) -> Vec<TypeDef> { inbound_defs(target).filter_is_instance() }

    pub fn referencing_top_level_defs(&self, target: TopLevelDef) -> Vec<TopLevelDef> {
        let result: HashSet<TopLevelDef> = Collections::new_set_from_map(IdentityHashMap::new());
        todo!("translate ForExpression at Kotlin line 112");
        return result;
    }

    fn require_belongs_to_schema(&self, target: Def) {
        todo!("translate CallExpression at Kotlin line 119");
    }
}

pub struct DefaultViaductReverseSchema_Companion {

}

impl DefaultViaductReverseSchema_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn new_identity_set(&self) -> HashSet<Def> { Collections::new_set_from_map(IdentityHashMap::new()) }

    fn containing_schema_of(&self, def: Def) -> Option<ViaductSchema> { todo!("translate WhenExpression at Kotlin line 128") }

    fn to_top_level_def(&self, def: Def) -> TopLevelDef { todo!("translate WhenExpression at Kotlin line 139") }
}
