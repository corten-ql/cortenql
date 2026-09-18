// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/SchemaDefinitionReconcilerTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct SchemaDefinitionReconcilerTest {
    pub root: File,
}

impl SchemaDefinitionReconcilerTest {
    pub fn new() -> Self {
        Self { root: todo!("derive property at Kotlin line 15") }
    }

    pub fn empty_source_collections_permit_built_in_only_assembly(&self) {
        assert!(read_types_from_files(vec![], self.root).types().is_empty());
    }

    pub fn empty_and_comment_only_files_do_not_alter_neighboring_definitions(&self) {
        let registry = SchemaDefinitionReconciler::parse_sources(sequence_of(todo!("translate BinaryExpression at Kotlin line 27"), todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 29")));
        let location = registry.types().get_value("Query".to_owned()).source_location;
        assert_eq!("types.graphqls".to_owned(), location.source_name);
        assert_eq!(3, location.line);
        assert_eq!(vec!["Query".to_owned()], registry.types().keys.to_list());
    }

    pub fn many_named_sources_preserve_ownership_coordinates_and_caller_order(&self) {
        let sources = (1 ..= 10000).as_sequence().todo!("translate CallExpression at Kotlin line 42");
        let registry = SchemaDefinitionReconciler::parse_sources(sources);
        assert_eq!((1 ..= 10000).todo!("translate CallExpression at Kotlin line 48"), registry.types().keys.to_list());
        registry.types().values.todo!("translate CallExpression at Kotlin line 49");
    }

    pub fn ordinary_declarations_and_extensions_retain_caller_order(&self) {
        let first = source("z.graphqls".to_owned(), "type Zebra { value: String }\nextend type Query { first: String }".to_owned());
        let second = source("a.graphqls".to_owned(), "type Query { zebra: Zebra }\nextend type Query { second: String }".to_owned());
        let registry = read_types_from_files(vec![first, second]);
        assert_eq!(vec!["Zebra".to_owned(), "Query".to_owned()], registry.types().keys.to_list());
        assert_eq!(vec!["first".to_owned(), "second".to_owned()], registry.object_type_extensions().get_value("Query".to_owned()).todo!("translate CallExpression at Kotlin line 63").todo!("translate CallExpression at Kotlin line 63"));
    }

    pub fn many_ordinary_extensions_retain_every_field_in_caller_order(&self) {
        let names = (1 ..= 10000).todo!("translate CallExpression at Kotlin line 69");
        let file = source("viaduct/schema/module/catalog/source/extensions.graphqls".to_owned(), names.todo!("translate CallExpression at Kotlin line 70"));
        let registry = read_types_from_files(vec![file], self.root);
        assert_eq!(names, registry.object_type_extensions().get_value("Query".to_owned()).todo!("translate CallExpression at Kotlin line 74").todo!("translate CallExpression at Kotlin line 74"));
    }

    pub fn large_sdl_retains_the_schema_parser_token_limits_and_source_coordinates(&self) {
        let path = "viaduct/schema/module/catalog/source/large.graphqls".to_owned();
        let sdl = "type Large {\n".to_owned() + (1 ..= 6000).todo!("translate CallExpression at Kotlin line 80") + "\n}".to_owned();
        let file = source(path, sdl);
        let registry = read_types_from_files(vec![file], self.root);
        let field = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 84")).field_definitions.last();
        assert_eq!("field6000".to_owned(), field.name);
        assert_eq!(path, field.source_location.source_name);
        assert_eq!(6001, field.source_location.line);
    }

    pub fn generated_default_winner_is_independent_of_input_enumeration_order(&self) {
        let first = source("viaduct/schema/module/alpha/generated/dev.example.defaults/types.graphqls".to_owned(), "\n\ntype Shared { value: String }".to_owned());
        let second = source("viaduct/schema/module/beta/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared { value: String }".to_owned());
        vec![vec![first, second], vec![second, first]].todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn mixed_generated_defaults_retain_developer_claim_and_original_source_positions(&self) {
        let developer = source("viaduct/schema/application/source/schemabase/types.graphqls".to_owned(), "\n\ntype Shared { a: Int b: String }".to_owned());
        let generated = source("viaduct/schema/module/catalog/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared { b: String a: Int }\n\ntype Extra { value: String }".to_owned());
        let registry = read_types_from_files(vec![generated, developer], self.root);
        assert_eq!("viaduct/schema/application/source/schemabase/types.graphqls".to_owned(), registry.types().get_value("Shared".to_owned()).source_location.source_name);
        assert_eq!(3, registry.types().get_value("Shared".to_owned()).source_location.line);
        let extra = registry.types().get_value("Extra".to_owned());
        assert_eq!("viaduct/schema/module/catalog/generated/dev.example.defaults/types.graphqls".to_owned(), extra.source_location.source_name);
        assert_eq!(3, extra.source_location.line);
        assert_eq!(1, extra.source_location.column);
        assert_eq!("type Shared { b: String a: Int }\n\ntype Extra { value: String }".to_owned(), generated.read_text());
    }

    pub fn custom_scalars_from_distinct_suppliers_cannot_be_collapsed(&self) {
        let first = source("viaduct/schema/plugin/dev.example.first/source/types.graphqls".to_owned(), "scalar FieldSet".to_owned());
        let second = source("viaduct/schema/module/catalog/generated/dev.example.second/types.graphqls".to_owned(), "scalar FieldSet".to_owned());
        let error = todo!("translate CallExpression at Kotlin line 124");
        assert!(todo!("translate PostfixExpression at Kotlin line 126").contains("viaduct/schema/plugin/dev.example.first/source/types.graphqls".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 127").contains("viaduct/schema/module/catalog/generated/dev.example.second/types.graphqls".to_owned()));
        assert_eq!(vec![SourceLocation::new(1, 1, "viaduct/schema/plugin/dev.example.first/source/types.graphqls".to_owned()), SourceLocation::new(1, 1, "viaduct/schema/module/catalog/generated/dev.example.second/types.graphqls".to_owned())], error.locations);
    }

    pub fn unchanged_bundled_definitions_retain_ordinary_duplicate_errors(&self) {
        let first = source("viaduct/schema/plugin/dev.example.first/source/types.graphqls".to_owned(), "type Shared { value: String }".to_owned());
        let second = source("viaduct/schema/plugin/dev.example.second/source/types.graphqls".to_owned(), first.read_text());
        todo!("translate CallExpression at Kotlin line 142");
    }

    pub fn explicit_roots_preserve_nested_resource_names_and_ignore_checkout_provenance_lookalikes(&self) {
        let artifact_root = self.root.resolve("viaduct/schema/plugin/checkout/source/build".to_owned()).todo!("translate CallExpression at Kotlin line 147");
        let name = "viaduct/schema/module/catalog/source/viaduct/schema/plugin/other/source/types.graphqls".to_owned();
        let file = artifact_root.resolve(name).todo!("translate CallExpression at Kotlin line 149");
        let definition = read_types_from_files(vec![file], artifact_root).scalars().get_value("Tenant".to_owned());
        assert_eq!(name, definition.source_location.source_name);
        assert_false(definition.source_location.source_name.starts_with(self.root.path));
    }

    pub fn malformed_plugin_sources_identify_supplier_and_original_line(&self) {
        vec!["viaduct/schema/plugin/dev.example.owner/source/bad.graphqls".to_owned(), "viaduct/schema/module/catalog/generated/dev.example.generator/bad.graphqls".to_owned()].todo!("translate CallExpression at Kotlin line 162");
    }

    pub fn differing_extension_member_claims_identify_both_files(&self) {
        let developer = source("viaduct/schema/module/catalog/source/type.graphqls".to_owned(), "type Query { field: String }".to_owned());
        let generated = source("viaduct/schema/module/catalog/generated/dev.example.defaults/extension.graphqls".to_owned(), "extend type Query { field: Int }".to_owned());
        let error = todo!("translate CallExpression at Kotlin line 182");
        assert!(todo!("translate PostfixExpression at Kotlin line 183").contains("Query.field".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 184").contains("viaduct/schema/module/catalog/source/type.graphqls".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 185").contains("viaduct/schema/module/catalog/generated/dev.example.defaults/extension.graphqls".to_owned()));
        assert_eq!(vec![SourceLocation::new(1, 14, "viaduct/schema/module/catalog/source/type.graphqls".to_owned()), SourceLocation::new(1, 21, "viaduct/schema/module/catalog/generated/dev.example.defaults/extension.graphqls".to_owned())], error.locations);
    }

    pub fn partially_overlapping_generated_extensions_identify_both_suppliers(&self) {
        let first = source("viaduct/schema/module/alpha/generated/dev.first/types.graphqls".to_owned(), "extend type Query { shared: Int a: Int }".to_owned());
        let second = source("viaduct/schema/module/beta/generated/dev.second/types.graphqls".to_owned(), "extend type Query { shared: Int b: Int }".to_owned());
        let error = todo!("translate CallExpression at Kotlin line 200");
        assert!(todo!("translate PostfixExpression at Kotlin line 202").contains("Query.shared".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 203").contains("Internal framework/plugin error".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 204").contains("dev.first/types.graphqls:1:".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 205").contains("dev.second/types.graphqls:1:".to_owned()), error.message);
    }

    pub fn identical_generated_extensions_collapse_before_member_validation(&self) {
        let first = source("viaduct/schema/module/alpha/generated/dev.defaults/types.graphqls".to_owned(), "extend type Query { shared: Int }".to_owned());
        let second = source("viaduct/schema/module/beta/generated/dev.defaults/types.graphqls".to_owned(), "extend type Query { shared: Int }".to_owned());
        let registry = read_types_from_files(vec![second, first], self.root);
        assert_eq!(1, registry.object_type_extensions().get_value("Query".to_owned()).len());
        assert_eq!("viaduct/schema/module/alpha/generated/dev.defaults/types.graphqls".to_owned(), registry.object_type_extensions().get_value("Query".to_owned()).single().source_location.source_name);
    }

    pub fn standard_scalar_defaults_retain_legacy_deduplication_across_suppliers(&self) {
        let developer = source("viaduct/schema/application/source/schemabase/types.graphqls".to_owned(), "scalar JSON".to_owned());
        let generated = source("viaduct/schema/module/catalog/generated/dev.example.defaults/types.graphqls".to_owned(), "scalar JSON".to_owned());
        assert_eq!(1, read_types_from_files(vec![generated, developer], self.root).scalars().values.todo!("translate CallExpression at Kotlin line 223"));
    }

    pub fn generated_directives_ignore_formatting_and_argument_order(&self) {
        let developer = source("viaduct/schema/application/source/schemabase/directives.graphqls".to_owned(), "directive @shared(value: String, limit: Int) on FIELD_DEFINITION".to_owned());
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/directives.graphqls".to_owned(), "# Default\ndirective @shared(limit: Int, value: String) on FIELD_DEFINITION".to_owned());
        let second = source("viaduct/schema/module/second/generated/dev.example.defaults/directives.graphqls".to_owned(), first.read_text());
        let registry = read_types_from_files(vec![first, second, developer], self.root);
        assert_eq!(1, registry.get_directive_definitions().len());
        assert_eq!("viaduct/schema/application/source/schemabase/directives.graphqls".to_owned(), registry.get_directive_definition("shared".to_owned()).get().source_location.source_name);
    }

    pub fn reordered_generated_fields_and_arguments_deduplicate(&self) {
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared { first(before: Int, after: Int): String second: ID }".to_owned());
        let second = source("viaduct/schema/module/second/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared { second: ID first(after: Int, before: Int): String }".to_owned());
        assert_eq!(1, read_types_from_files(vec![first, second], self.root).types().len());
    }

    pub fn generated_enum_values_and_union_members_must_preserve_declaration_order(&self) {
        let variants = vec![todo!("translate BinaryExpression at Kotlin line 249"), todo!("translate BinaryExpression at Kotlin line 250")];
        variants.todo!("translate CallExpression at Kotlin line 252");
    }

    pub fn matching_generated_enum_and_union_order_still_deduplicates(&self) {
        let sdl = "enum Shared { SECOND FIRST }\nunion Choice = Zebra | Alpha".to_owned();
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/types.graphqls".to_owned(), sdl);
        let second = source("viaduct/schema/module/second/generated/dev.example.defaults/types.graphqls".to_owned(), sdl);
        let registry = read_types_from_files(vec![second, first], self.root);
        assert_eq!(vec!["SECOND".to_owned(), "FIRST".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 271")).enum_value_definitions.todo!("translate CallExpression at Kotlin line 271"));
        assert_eq!(vec!["Zebra".to_owned(), "Alpha".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 272")).member_types.todo!("translate CallExpression at Kotlin line 272"));
    }

    pub fn additive_extensions_survive_while_identical_generated_extensions_deduplicate(&self) {
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/extensions.graphqls".to_owned(), "extend type Shared { first(value: ID, limit: Int): String }\nextend schema { mutation: Mutation }".to_owned());
        let identical = source("viaduct/schema/module/second/generated/dev.example.defaults/extensions.graphqls".to_owned(), "extend type Shared { first(limit: Int, value: ID): String }".to_owned());
        let additive = source("viaduct/schema/module/third/generated/dev.example.defaults/extensions.graphqls".to_owned(), "extend type Shared { second: String }\nextend schema { subscription: Subscription }".to_owned());
        let registry = read_types_from_files(vec![first, identical, additive], self.root);
        assert_eq!(vec!["first".to_owned(), "second".to_owned()], registry.object_type_extensions().get_value("Shared".to_owned()).todo!("translate CallExpression at Kotlin line 287").todo!("translate CallExpression at Kotlin line 287"));
        assert_eq!(2, registry.schema_extension_definitions.len());
    }

    pub fn type_kinds_share_a_namespace_and_conflict_diagnostics_retain_both_claims(&self) {
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/type.graphqls".to_owned(), "type Shared { value: String }".to_owned());
        let second = source("viaduct/schema/module/second/generated/dev.example.defaults/type.graphqls".to_owned(), "enum Shared { VALUE }".to_owned());
        let error = todo!("translate CallExpression at Kotlin line 296");
        assert!(todo!("translate PostfixExpression at Kotlin line 298").contains("'Shared'".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 299").contains("viaduct/schema/module/first/generated/dev.example.defaults/type.graphqls".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 300").contains("viaduct/schema/module/second/generated/dev.example.defaults/type.graphqls".to_owned()));
    }

    pub fn directive_application_order_distinguishes_generated_definitions_and_members(&self) {
        let variants = vec![todo!("translate BinaryExpression at Kotlin line 306"), todo!("translate BinaryExpression at Kotlin line 307"), todo!("translate BinaryExpression at Kotlin line 308")];
        variants.todo!("translate CallExpression at Kotlin line 310");
    }

    pub fn matching_directive_order_still_permits_reordered_fields_and_arguments(&self) {
        let first = source("viaduct/schema/module/first/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared @tag(value: 1) @tag(value: 2) { first(before: Int, after: Int): String second: ID }".to_owned());
        let second = source("viaduct/schema/module/second/generated/dev.example.defaults/types.graphqls".to_owned(), "type Shared @tag(value: 1) @tag(value: 2) { second: ID first(after: Int, before: Int): String }".to_owned());
        assert_eq!(1, read_types_from_files(vec![first, second], self.root).types().len());
    }

    pub fn directive_repeatability_descriptions_and_ordered_default_lists_are_significant(&self) {
        let variants = vec![todo!("translate BinaryExpression at Kotlin line 334"), todo!("translate BinaryExpression at Kotlin line 335"), todo!("translate BinaryExpression at Kotlin line 336")];
        variants.todo!("translate CallExpression at Kotlin line 338");
    }

    fn source(&self, path: String, sdl: String) -> Inferred { self.root.resolve(path).todo!("translate CallExpression at Kotlin line 348") }
}
