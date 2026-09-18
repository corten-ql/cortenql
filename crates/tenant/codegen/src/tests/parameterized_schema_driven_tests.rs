// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/testschema/ParameterizedSchemaDrivenTests.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::JavaName;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_invariants::failure_collector::FailureCollector;
use crate::code_gen_args::CodeGenArgs;
use crate::grt_class_files_builder::GRTClassFilesBuilder;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::tests::class_resolver::ClassResolver;
use crate::tests::exerciser::Exerciser;
use vd_shared_utils::timer::Timer;

// Kotlin line 27
pub struct ParameterizedSchemaDrivenTests {

}

impl ParameterizedSchemaDrivenTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn successful_reflection_driven_exercises_v2(&self, schema_name: String, schema_files: Vec<File>) {
        todo!("translate CallExpression at Kotlin line 83");
    }

    pub fn invalid_reflection_driven_exercises_v2(&self, schema_name: String, schema_files: Vec<File>) {
        todo!("translate CallExpression at Kotlin line 98");
    }

    fn reflection_driven_exercises_v2(&self, schema_name: String, schema_files: Vec<File>, assert: Box<dyn Fn(FailureCollector) -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 118") }
}

pub struct ParameterizedSchemaDrivenTests_Companion {
    success_schema_configs: Inferred,
    invalid_schema_configs: Vec<(String, Vec<String>)>,
}

impl ParameterizedSchemaDrivenTests_Companion {
    pub fn new() -> Self {
        Self { success_schema_configs: vec![todo!("translate BinaryExpression at Kotlin line 37"), todo!("translate BinaryExpression at Kotlin line 38"), todo!("translate BinaryExpression at Kotlin line 39"), todo!("translate BinaryExpression at Kotlin line 40"), todo!("translate BinaryExpression at Kotlin line 41"), todo!("translate BinaryExpression at Kotlin line 42"), todo!("translate BinaryExpression at Kotlin line 43")], invalid_schema_configs: vec![todo!("translate BinaryExpression at Kotlin line 46")] }
    }

    pub fn successful_schema_test_cases(&self) -> Vec<Arguments> { self.success_schema_configs.todo!("translate CallExpression at Kotlin line 51") }

    pub fn invalid_schema_test_cases(&self) -> Vec<Arguments> { self.invalid_schema_configs.todo!("translate CallExpression at Kotlin line 57") }

    fn prepare_schema_files(&self, resource_paths: Vec<String>) -> Vec<File> {
        return resource_paths.todo!("translate CallExpression at Kotlin line 62");
    }
}
