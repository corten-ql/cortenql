// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/BlackBoxToRegistryTest.kt
use std::collections::{HashMap, HashSet};
use crate::invariants::check_viaduct_schema_invariants;
use crate::to_registry::TypeDefinitionRegistryOptions;
use crate::to_registry::to_registry;
use crate::to_registry::to_registry_without_extension_type_definitions;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::test_schemas::TestSchemas;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 24
pub trait BlackBoxToRegistryTest {
    fn runtime_registry_preserves_source_paths_on_types_scalars_and_extensions(&self) {
        let reader = MultiSourceReader::new_multi_source_reader()::track_data(true)::reader(StringReader::new(todo!("translate StringTemplateExpression at Kotlin line 43").trim_indent()), "base.graphqls".to_owned())::reader(StringReader::new(todo!("translate StringTemplateExpression at Kotlin line 56").trim_indent()), "extension.graphqls".to_owned())::build();
        let schema = gj_schema_raw_from_registry(reader.todo!("translate CallExpression at Kotlin line 68"));
        let registry = schema.to_registry(TypeDefinitionRegistryOptions::runtime);
        assert_eq!("base.graphqls".to_owned(), registry.types().get_value("Query".to_owned()).source_location.source_name, "Query source".to_owned());
        assert_eq!("base.graphqls".to_owned(), todo!("translate PostfixExpression at Kotlin line 73").source_location.source_name, "Custom scalar source".to_owned());
        assert_eq!("extension.graphqls".to_owned(), todo!("translate PostfixExpression at Kotlin line 74").single().source_location.source_name, "Query extension source".to_owned());
        assert_eq!("extension.graphqls".to_owned(), todo!("translate PostfixExpression at Kotlin line 75").single().source_location.source_name, "Input extension source".to_owned());
        assert_eq!("extension.graphqls".to_owned(), todo!("translate PostfixExpression at Kotlin line 76").single().source_location.source_name, "Choice extension source".to_owned());
        assert_eq!("extension.graphqls".to_owned(), todo!("translate PostfixExpression at Kotlin line 77").single().source_location.source_name, "Result extension source".to_owned());
    }
    fn compilation_registries_remain_parseable_when_projected_extensions_contain_only_directives(&self) {
        let registry = SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 83").trim_indent());
        let original_schema = gj_schema_raw_from_registry(registry);
        let compilation_options = vec![todo!("translate BinaryExpression at Kotlin line 97"), todo!("translate BinaryExpression at Kotlin line 98")];
        todo!("translate ForExpression at Kotlin line 100");
    }
    fn explicit_null_directive_arguments_override_nonnull_defaults(&self) {
        assert_to_registry_round_trip(todo!("translate StringTemplateExpression at Kotlin line 114").trim_indent());
    }
    fn directive_and_interface_only_extensions_survive_registry_conversion(&self) {
        assert_to_registry_round_trip(todo!("translate StringTemplateExpression at Kotlin line 124").trim_indent());
    }
    fn assert_to_registry_round_trip(&self, full_sdl: String) {
        let registry = SchemaParser::new()::parse(full_sdl);
        let original_schema = gj_schema_raw_from_registry(registry);
        let round_tripped_registry = original_schema.to_registry(TypeDefinitionRegistryOptions::runtime);
        let round_tripped_schema = gj_schema_raw_from_registry(round_tripped_registry);
        let checker = FailureCollector::new();
        check_viaduct_schema_invariants(original_schema, checker);
        check_viaduct_schema_invariants(round_tripped_schema, checker);
        SchemaDiff::new(original_schema, round_tripped_schema, checker)::diff();
        checker.assert_empty("\n".to_owned());
    }
    fn registry_conversions_preserve_descriptions_in_introspection(&self) {
        let original = SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 161").trim_indent());
        let schema = gj_schema_raw_from_registry(original);
        let expected = introspect_descriptions(original);
        assert_eq!(expected, introspect_descriptions(schema.to_registry(TypeDefinitionRegistryOptions::no_stubs)));
        assert_eq!(expected, introspect_descriptions(schema.to_registry_without_extension_type_definitions(TypeDefinitionRegistryOptions::no_stubs)));
    }
    fn introspect_descriptions(&self, registry: TypeDefinitionRegistry) -> HashMap<String, Option<KotlinAny>> {
        let queries = vec!["Query".to_owned(), "Item".to_owned(), "Input".to_owned(), "Status".to_owned(), "Result".to_owned(), "CustomScalar".to_owned()].todo!("translate CallExpression at Kotlin line 195") + (todo!("translate BinaryExpression at Kotlin line 204"));
        let graph_ql = GraphQL::new_graph_ql(UnExecutableSchemaGenerator::make_un_executable_schema(registry))::build();
        return queries.todo!("translate CallExpression at Kotlin line 206");
    }
    fn to_registry_round_trip_for_directive_schemas(&self) {
        assert_all(TestSchemas::directive::todo!("translate CallExpression at Kotlin line 217"));
    }
    fn to_registry_round_trip_for_enum_schemas(&self) {
        assert_all(TestSchemas::enum_::todo!("translate CallExpression at Kotlin line 227"));
    }
    fn to_registry_round_trip_for_input_schemas(&self) {
        assert_all(TestSchemas::input::todo!("translate CallExpression at Kotlin line 237"));
    }
    fn to_registry_round_trip_for_interface_schemas(&self) {
        assert_all(TestSchemas::interface::todo!("translate CallExpression at Kotlin line 247"));
    }
    fn to_registry_round_trip_for_object_schemas(&self) {
        assert_all(TestSchemas::object::todo!("translate CallExpression at Kotlin line 257"));
    }
    fn to_registry_round_trip_for_scalar_schemas(&self) {
        assert_all(TestSchemas::scalar::todo!("translate CallExpression at Kotlin line 267"));
    }
    fn to_registry_round_trip_for_union_schemas(&self) {
        assert_all(TestSchemas::union::todo!("translate CallExpression at Kotlin line 277"));
    }
    fn to_registry_round_trip_for_root_schemas(&self) {
        assert_all(TestSchemas::root::todo!("translate CallExpression at Kotlin line 287"));
    }
    fn to_registry_round_trip_for_complex_schemas(&self) {
        assert_all(TestSchemas::complex::todo!("translate CallExpression at Kotlin line 297"));
    }
}
