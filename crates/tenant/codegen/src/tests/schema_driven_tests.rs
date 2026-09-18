// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/testschema/SchemaDrivenTests.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::JavaName;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_invariants::failure_collector::FailureCollector;
use crate::code_gen_args::CodeGenArgs;
use crate::grt_class_files_builder::GRTClassFilesBuilder;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::viaduct_schema_extensions::hash_for_sharding;
use crate::tests::class_resolver::ClassResolver;
use crate::tests::exerciser::Exerciser;
use crate::tests::assumed_classes::assumed_classes_for_codegen;
use vd_shared_utils::timer::Timer;

// Kotlin line 29
pub struct SchemaDrivenTests {

}

impl SchemaDrivenTests {
    pub fn new() -> Self {
        Self {  }
    }

    fn prepare_schema_files(&self) -> Vec<File> { vec!["graphql/bytecode_test_schema.graphqls".to_owned(), "graphql/classic.graphqls".to_owned()].todo!("translate CallExpression at Kotlin line 34") }

    pub fn reflection_driven_exercises_v2(&self) { todo!("translate CallExpression at Kotlin line 49") }

    fn prepare_code_gen_args(&self, schema: ViaductGraphQLSchema, pkg_for_generated_classes: String) -> CodeGenArgs { CodeGenArgs::new(None, pkg_for_generated_classes, false, false, None, 0, 1, Timer::new(), ViaductBaseTypeMapper::new(schema)) }

    pub fn build_class_loader_succeeds_with_custom_scalar_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 115").trim_indent();
        let schema = ViaductGraphQLSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        let args = prepare_code_gen_args(schema, "viaduct.api.grts".to_owned());
        todo!("translate CallExpression at Kotlin line 125");
    }

    pub fn strict_and_soft_getters_for_primitive_interface_fields_are_synchronous(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent();
        let schema = ViaductGraphQLSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        let args = prepare_code_gen_args(schema, "viaduct.api.grts".to_owned());
        let class_loader = GRTClassFilesBuilder::new(args)::add_all(schema)::build_class_loader();
        vec!["Event".to_owned(), "ActivityClaimEvent".to_owned()].todo!("translate CallExpression at Kotlin line 152");
    }

    pub fn generated_object_and_connection_builders_return_their_concrete_type_from_put(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 162").trim_indent();
        let schema = ViaductGraphQLSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        let class_loader = GRTClassFilesBuilder::new(prepare_code_gen_args(schema, "viaduct.api.grts".to_owned()))::add_all(schema)::build_class_loader();
        vec!["Post".to_owned(), "PostConnection".to_owned()].todo!("translate CallExpression at Kotlin line 176");
    }

    pub fn build_class_loader_succeeds_when_connection_edge_type_is_in_a_different_shard(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 205").trim_indent();
        let schema = ViaductGraphQLSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        let worker_count = 2;
        assert_eq!(0, todo!("translate PostfixExpression at Kotlin line 228").hash_for_sharding() % worker_count, "FooConnection must hash to shard 0 for this test to exercise the cross-shard path".to_owned());
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 233").hash_for_sharding() % worker_count, "FooEdge must hash to shard 1 for this test to exercise the cross-shard path".to_owned());
        let args = prepare_code_gen_args(schema, "test.pkg".to_owned()).copy(worker_count, 0);
        todo!("translate CallExpression at Kotlin line 245");
    }

    pub fn invariant_checker(&self) {
        let sdl = DefaultSchemaFactory::get_default_sdl(prepare_schema_files(), DefaultSchemaFactory::include_node_schema::always, DefaultSchemaFactory::include_node_schema::never);
        let schema = ViaductGraphQLSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        let args = prepare_code_gen_args(schema, "com.airbnb.viaduct.schema.generated".to_owned());
        GRTClassFilesBuilder::new(args)::add_all(schema)::check_invariants(assumed_classes_for_codegen)::is_empty;
    }
}
