// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/testschema/AccessorNameCollisionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use crate::code_gen_args::CodeGenArgs;
use crate::grt_class_files_builder::GRTClassFilesBuilder;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::config::cfg;
use vd_shared_utils::timer::Timer;

// Kotlin line 19
pub struct AccessorNameCollisionTest {

}

impl AccessorNameCollisionTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn generate(&self, sdl: String) -> ClassLoader {
        let sdl_file = File::create_temp_file("collision-".to_owned(), ".graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 29");
        let default_sdl = DefaultSchemaFactory::get_default_sdl(vec![sdl_file], DefaultSchemaFactory::include_node_schema::always, DefaultSchemaFactory::include_node_schema::never);
        let schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl + "\n".to_owned() + default_sdl));
        let args = CodeGenArgs::new(None, "viaduct.api.grts".to_owned(), false, false, None, 0, 1, Timer::new(), ViaductBaseTypeMapper::new(schema));
        return GRTClassFilesBuilder::new(args)::add_all(schema)::build_class_loader();
    }

    fn assert_rejects(&self, sdl: String, expected_in_message: String) {
        let error = todo!("translate CallExpression at Kotlin line 58");
        assert!(todo!("translate PostfixExpression at Kotlin line 60").contains(expected_in_message), todo!("translate StringTemplateExpression at Kotlin line 61"));
    }

    pub fn object_field_colliding_with_a_strict_accessor_is_rejected(&self) {
        assert_rejects(todo!("translate StringTemplateExpression at Kotlin line 68").trim_indent(), "fields `foo` and `fooOrThrow` both generate `getFooOrThrow`".to_owned());
    }

    pub fn interface_field_colliding_with_a_strict_accessor_is_rejected(&self) {
        assert_rejects(todo!("translate StringTemplateExpression at Kotlin line 79").trim_indent(), "fields `foo` and `fooOrThrow` both generate `getFooOrThrow`".to_owned());
    }

    pub fn interface_field_colliding_with_an_inherited_accessor_is_rejected(&self) {
        assert_rejects(todo!("translate StringTemplateExpression at Kotlin line 91").trim_indent(), "fields `foo` and `fooOrThrow` both generate `getFooOrThrow`".to_owned());
    }

    pub fn is_prefixed_field_colliding_with_a_strict_accessor_is_rejected(&self) {
        assert_rejects(todo!("translate StringTemplateExpression at Kotlin line 104").trim_indent(), "fields `isReady` and `isReadyOrThrow` both generate `isReadyOrThrow`".to_owned());
    }

    pub fn object_fields_differing_only_by_an_or_null_suffix_are_generated(&self) {
        todo!("translate CallExpression at Kotlin line 114");
    }

    pub fn suffix_named_fields_without_siblings_are_generated(&self) {
        todo!("translate CallExpression at Kotlin line 126");
    }

    pub fn ordinary_fields_are_generated(&self) {
        todo!("translate CallExpression at Kotlin line 138");
    }

    pub fn emitted_accessor_names_match_the_suffix_list_the_check_uses(&self) {
        let class_loader = generate(todo!("translate StringTemplateExpression at Kotlin line 152").trim_indent());
        let emitted = class_loader.load_class("viaduct.api.grts.Fine".to_owned()).declared_methods.todo!("translate CallExpression at Kotlin line 159").todo!("translate CallExpression at Kotlin line 160").to_set();
        assert_eq!(cfg.field_accessor_suffixes.todo!("translate CallExpression at Kotlin line 162").to_set(), emitted);
    }
}
