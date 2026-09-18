// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/WithSchema.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;

// Kotlin line 5
pub fn with_schema(pkg_name: String, sdl: String, block: Inferred) -> Inferred { WithSchema::new(pkg_name, sdl)::block() }

// Kotlin line 11
pub struct WithSchema {
    pub pkg_name: String,
    pub sdl: String,
    pub schema: Inferred,
    pub base_type_mapper: Inferred,
}

impl WithSchema {
    pub fn new(pkg_name: String, sdl: String) -> Self {
        Self { pkg_name, sdl, schema: create_schema(sdl), base_type_mapper: ViaductBaseTypeMapper::new(self.schema) }
    }
}
