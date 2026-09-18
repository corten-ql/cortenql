// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/SchemaProvenanceTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::viaduct_resource_paths::ViaductResourceClaims;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;

// Kotlin line 12
pub struct SchemaProvenanceTest {

}

impl SchemaProvenanceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn portable_paths_reject_traversal_reserved_components_and_unsafe_filenames(&self) {
        vec!["".to_owned(), ".".to_owned(), "..".to_owned(), "---".to_owned(), "CON".to_owned(), "nul.txt".to_owned(), "plugin.".to_owned(), "a/b".to_owned(), "a\\b".to_owned(), "C:".to_owned(), "x ".to_owned(), "x\n".to_owned()].todo!("translate CallExpression at Kotlin line 15");
        vec!["../outside.graphqls".to_owned(), "/absolute.graphqls".to_owned(), "nested//file.graphqls".to_owned(), "types/CON.graphqls".to_owned(), "COM¹.graphqls".to_owned(), "file?.graphqls".to_owned(), "file\u0085.graphqls".to_owned(), "file. ".to_owned()].todo!("translate CallExpression at Kotlin line 18");
        assert_null(SchemaProvenance::parse("schema/plugin/dev.plugin/source/legacy.graphqls".to_owned()));
    }

    pub fn portable_collisions_identify_both_contributors_including_case_and_unicode_aliases(&self) {
        vec![todo!("translate BinaryExpression at Kotlin line 26"), todo!("translate BinaryExpression at Kotlin line 26")].todo!("translate CallExpression at Kotlin line 26");
    }

    pub fn stage_translation_and_archive_mapping_preserve_identity_and_source_names(&self) {
        let prepared = "viaduct/schema/module/catalog.pricing/generated/dev.generator/types/product.graphqls".to_owned();
        let central = ViaductResourcePaths::at_stage(prepared, "central-schema".to_owned());
        let final_ = ViaductResourcePaths::at_stage(central, "final-schema".to_owned());
        assert_eq!("viaduct/final-schema/module/catalog.pricing/generated/dev.generator/types/product.graphqls".to_owned(), final_);
        assert_eq!(SchemaProvenance::parse(prepared), SchemaProvenance::parse(final_));
        assert_eq!(final_, ViaductResourcePaths::from_archive(ViaductResourcePaths::archive(final_)));
        todo!("translate CallExpression at Kotlin line 45");
        todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn path_builders_round_trip_source_and_generated_ownership(&self) {
        assert_eq!("viaduct/central-schema/plugin/viaduct.core/generated/viaduct.core/BUILTIN_SCHEMA.graphqls".to_owned(), SchemaProvenance::builtin_schema_file);
        let cases = vec![todo!("translate BinaryExpression at Kotlin line 53"), todo!("translate BinaryExpression at Kotlin line 54"), todo!("translate BinaryExpression at Kotlin line 55"), todo!("translate BinaryExpression at Kotlin line 56"), todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 58")];
        cases.todo!("translate CallExpression at Kotlin line 60");
    }

    pub fn built_in_and_framework_scalars_never_become_plugin_scalars(&self) {
        let path = "viaduct/schema/plugin/dev.plugin/source/types.graphqls".to_owned();
        vec!["ID".to_owned(), "String".to_owned(), "Int".to_owned(), "Float".to_owned(), "Boolean".to_owned(), "BackingData".to_owned(), "Date".to_owned(), "DateTime".to_owned(), "BigDecimal".to_owned(), "BigInteger".to_owned(), "Byte".to_owned(), "Short".to_owned(), "JSON".to_owned(), "Time".to_owned(), "Long".to_owned()].todo!("translate CallExpression at Kotlin line 66");
        assert!(SchemaProvenance::is_plugin_scalar("PluginValue".to_owned(), path));
        assert_false(SchemaProvenance::is_plugin_scalar("PluginValue".to_owned(), "viaduct/schema/module/catalog/source/types.graphqls".to_owned()));
    }

    pub fn source_ownership_and_generator_identity_are_distinct(&self) {
        let source = todo!("translate PostfixExpression at Kotlin line 75");
        assert_eq!("dev.example.plugin".to_owned(), source.supplying_plugin);
        assert_null(source.tenant_module);
        assert_eq!("nested/directives.graphqls".to_owned(), source.relative_path);
        let generated = todo!("translate PostfixExpression at Kotlin line 79");
        assert_eq!("catalog.types".to_owned(), generated.owner);
        assert_eq!("catalog/types".to_owned(), generated.tenant_module);
        assert_eq!("dev.example.generator".to_owned(), generated.supplying_plugin);
        assert_null(todo!("translate PostfixExpression at Kotlin line 83").supplying_plugin);
    }

    pub fn malformed_paths_cannot_claim_plugin_ownership(&self) {
        vec!["viaduct/schema/plugin/id/source".to_owned(), "viaduct/schema/plugin/id/generated/file.graphqls".to_owned(), "viaduct/schema/plugin/id/source/../file.graphqls".to_owned(), "/viaduct/schema/plugin/id/source/file.graphqls".to_owned(), "viaduct/schema/module//source/file.graphqls".to_owned()].todo!("translate CallExpression at Kotlin line 94");
    }

    pub fn nested_resource_directories_cannot_change_ownership(&self) {
        let source = todo!("translate PostfixExpression at Kotlin line 101");
        assert_eq!("good".to_owned(), source.supplying_plugin);
        assert_eq!("viaduct/schema/plugin/other/source/types.graphqls".to_owned(), source.relative_path);
        assert_null(todo!("translate PostfixExpression at Kotlin line 104").supplying_plugin);
    }
}
