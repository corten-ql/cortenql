// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/UnionGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 7
pub fn union_gen_v2(receiver: GRTClassFilesBuilder, def: Union) {
    km_class_files_builder.custom_class_builder(ClassKind::interface, def.name.km_fqn(pkg)).todo!("translate CallExpression at Kotlin line 11");
}
