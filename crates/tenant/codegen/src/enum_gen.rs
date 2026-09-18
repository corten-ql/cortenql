// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/EnumGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 6
pub fn enum_gen(receiver: GRTClassFilesBuilder, def: Enum) {
    km_class_files_builder.enum_class_builder(def.name.km_fqn(pkg), def.values.todo!("translate CallExpression at Kotlin line 9")).todo!("translate CallExpression at Kotlin line 10");
}
