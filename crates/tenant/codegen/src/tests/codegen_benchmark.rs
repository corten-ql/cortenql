// Draft only. Source core/tenant/codegen/src/jmh/kotlin/viaduct/tenant/codegen/bytecode/CodegenBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use vd_shared_utils::timer::Timer;

// Kotlin line 26
pub struct CodegenBenchmark {
    schema: ViaductSchema,
}

impl CodegenBenchmark {
    pub fn new() -> Self {
        Self { schema: todo!("derive property at Kotlin line 43") }
    }

    pub fn setup(&self) {
        let resource_path = "large-schema-4/large-schema-4.graphqls.zip".to_owned();
        let zip_resource = Resources::get_resource(resource_path);
        let temp_file = File::create_temp_file("large-schema-4".to_owned(), ".graphqls".to_owned());
        todo!("translate TryExpression at Kotlin line 54");
    }

    pub fn codegen_end_to_end(&self, bh: Blackhole) {
        let output_dir = Files::create_temp_directory("codegen-benchmark".to_owned())::to_file();
        todo!("translate TryExpression at Kotlin line 71");
    }

    fn create_grt_builder(&self, schema: ViaductSchema, pkg: String) -> GRTClassFilesBuilder {
        let args = CodeGenArgs::new(None, pkg, false, false, None, 0, 1, Timer::new(), ViaductBaseTypeMapper::new(schema));
        return GRTClassFilesBuilder::new(args);
    }
}

pub struct CodegenBenchmark_Companion {
    pkg: String,
}

impl CodegenBenchmark_Companion {
    pub fn new() -> Self {
        Self { pkg: "benchmark.codegen".to_owned() }
    }
}
