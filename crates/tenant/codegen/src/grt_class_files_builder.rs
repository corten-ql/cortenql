// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/GRTClassFilesBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 6
pub struct GRTClassFilesBuilder {
    pub args: CodeGenArgs,
}

impl GRTClassFilesBuilder {
    pub fn new(args: CodeGenArgs) -> Self {
        Self { args }
    }

    pub fn setup(&self) {
        cfg.imported_classes.todo!("translate CallExpression at Kotlin line 10");
    }

    pub fn is_generated(&self, def: TypeDef) -> bool { (todo!("translate SafeQualifiedExpression at Kotlin line 14").unwrap_or_else(|| true)) && todo!("translate IsExpression at Kotlin line 15") && !def.name.starts_with("__".to_owned()) }

    pub fn add_enum(&self, def: Enum) {
        if !is_generated(def) { return };
        enum_gen(def);
    }

    pub fn add_union(&self, def: Union) {
        if !is_generated(def) { return };
        union_gen_v2(def);
    }

    pub fn add_input(&self, def: Input) {
        if !is_generated(def) { return };
        input_gen(def);
    }

    pub fn add_interface(&self, def: Interface) {
        if !is_generated(def) { return };
        interface_gen(def);
    }

    pub fn add_object(&self, def: Object) {
        if !is_generated(def) { return };
        object_gen_v2(def);
        todo!("translate ForExpression at Kotlin line 42");
    }
}
