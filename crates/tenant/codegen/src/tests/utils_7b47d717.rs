// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/Utils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use vd_shared_utils::timer::Timer;

// Kotlin line 10
pub fn mk_schema(sdl: String) -> ViaductSchema {
    let tdr = SchemaParser::new()::parse(sdl);
    return ViaductSchema::from_type_definition_registry(tdr);
}

// Kotlin line 15
pub fn mk_kotlin_grt_files_builder(schema: ViaductSchema, pkg: String) -> KotlinGRTFilesBuilder {
    let builder = KotlinGRTFilesBuilderImpl::new(KotlinCodeGenArgs::new(pkg, File::create_temp_file("kotlingrt_".to_owned(), None), Timer::new(), ViaductBaseTypeMapper::new(schema)));
    builder.init_schema_for_test(schema);
    return builder;
}
