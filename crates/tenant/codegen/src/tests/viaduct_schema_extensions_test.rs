// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/ViaductSchemaExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::km_class_files_builder::KmClassFilesBuilder;
use vd_shared_codegen::names::JavaBinaryName;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_reverse_schema::ViaductReverseSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use crate::tests::utils::field;
use crate::tests::utils::typedef;

// Kotlin line 27
pub struct ViaductSchemaExtensionsTest {

}

impl ViaductSchemaExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn explicit_provenance_owns_tenant_identity_before_nested_resource_paths(&self) {
        assert_eq!("catalog".to_owned(), ViaductSchema::SourceLocation::new("viaduct/schema/module/catalog/source/modules/other/schema/types.graphqls".to_owned())::tenant_module);
        assert_null(ViaductSchema::SourceLocation::new("viaduct/schema/plugin/dev.example.owner/source/modules/other/schema/types.graphqls".to_owned())::tenant_module);
        assert_null(ViaductSchema::SourceLocation::new("viaduct/schema/application/source/common/modules/other/schema/types.graphqls".to_owned())::tenant_module);
        assert_eq!("presentation/catalog".to_owned(), ViaductSchema::SourceLocation::new("projects/viaduct/modules/presentation/catalog/schema/src/main/resources/types.graphqls".to_owned())::tenant_module);
    }

    pub fn bazel_schema_source_names_retain_tenant_ownership_through_schema_parsing(&self) {
        todo!("translate ForExpression at Kotlin line 39");
    }

    pub fn plugin_scalar_arguments_use_json_kotlin_types_through_nullable_and_nonnull_wrappers(&self) {
        let reader = MultiSourceReader::new_multi_source_reader()::reader(StringReader::new("scalar FieldSet\ntype Query { echo(value: FieldSet, required: FieldSet!, nested: [[FieldSet!]!]): String }\n".to_owned()), "viaduct/schema/plugin/dev.example.federation/source/schema.graphqls".to_owned())::build();
        let schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(reader));
        let args = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 57")).fields.single().args.to_list();
        let mapper = ViaductBaseTypeMapper::new(schema);
        assert_eq!("kotlin/Any".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 59")).name);
        assert!(args[0].type_.is_nullable);
        assert_false(args[1].type_.is_nullable);
        args[0].assert_kotlin_type_string("kotlin.Any?".to_owned(), mapper);
        args[1].assert_kotlin_type_string("kotlin.Any".to_owned(), mapper);
        args[2].assert_kotlin_type_string("kotlin.collections.List<kotlin.collections.List<kotlin.Any>>?".to_owned(), mapper);
    }

    fn mk_schema(&self, schema_text: String, schema_file_path: String, repo_root: File) -> ViaductSchema {
        let schema_file = repo_root.resolve(format!("{}", schema_file_path));
        schema_file.parent_file.mkdirs();
        schema_file.create_new_file();
        schema_file.write_text(schema_text);
        return ViaductSchema::from_type_definition_registry(vec![schema_file]);
    }

    fn mk_compiled_schema(&self, schema_text: String) -> ViaductSchema {
        let schema_file = File::create_temp_file("schema".to_owned(), ".graphqls".to_owned());
        schema_file.write_text(schema_text);
        schema_file.delete_on_exit();
        return ViaductSchema::from_graph_ql_schema(vec![schema_file]);
    }

    pub fn is_selective_resolver_survives_graph_ql_schema_extension_decoding(&self) {
        let schema = mk_compiled_schema(todo!("translate StringTemplateExpression at Kotlin line 89").trim_indent());
        assert!(schema.field("Query".to_owned(), "foo".to_owned()).is_selective_resolver);
        let binary_file = File::create_temp_file("schema".to_owned(), ".bgql".to_owned());
        binary_file.delete_on_exit();
        schema.to_binary_file(binary_file);
        let round_tripped = ViaductSchema::from_binary_file(binary_file);
        assert!(round_tripped.field("Query".to_owned(), "foo".to_owned()).is_selective_resolver);
    }

    pub fn is_batching_resolver_survives_graph_ql_schema_extension_decoding(&self) {
        let schema = mk_compiled_schema(todo!("translate StringTemplateExpression at Kotlin line 119").trim_indent());
        assert!(schema.field("Query".to_owned(), "foo".to_owned()).is_batching_resolver);
        let binary_file = File::create_temp_file("schema".to_owned(), ".bgql".to_owned());
        binary_file.delete_on_exit();
        schema.to_binary_file(binary_file);
        let round_tripped = ViaductSchema::from_binary_file(binary_file);
        assert!(round_tripped.field("Query".to_owned(), "foo".to_owned()).is_batching_resolver);
    }

    pub fn is_selective_resolver_supports_legacy_selective_directive_arg(&self) {
        let schema = mk_compiled_schema(todo!("translate StringTemplateExpression at Kotlin line 149").trim_indent());
        assert!(schema.field("Query".to_owned(), "foo".to_owned()).is_selective_resolver);
    }

    pub fn is_node_object(&self) {
        assert_false(create_schema("type Obj { empty: Int }".to_owned()).typedef("Obj".to_owned()).is_node);
        assert_false(create_schema("type Node { empty: Int }".to_owned()).typedef("Node".to_owned()).is_node);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 171").trim_indent()).todo!("translate CallExpression at Kotlin line 175");
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 180").trim_indent()).todo!("translate CallExpression at Kotlin line 184");
    }

    pub fn is_node_scalar(&self) {
        assert_false(create_schema("scalar Scalar".to_owned()).typedef("Scalar".to_owned()).is_node);
        assert_false(create_schema("scalar Node".to_owned()).typedef("Node".to_owned()).is_node);
    }

    pub fn is_node_enum(&self) {
        assert_false(create_schema("enum E { empty }".to_owned()).typedef("E".to_owned()).is_node);
        assert_false(create_schema("enum Node { empty }".to_owned()).typedef("Node".to_owned()).is_node);
    }

    pub fn is_node_interface(&self) {
        assert_false(create_schema("interface I { empty: Int }".to_owned()).typedef("I".to_owned()).is_node);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent()).todo!("translate CallExpression at Kotlin line 210");
        assert!(create_schema("interface Node { empty: Int }".to_owned()).typedef("Node".to_owned()).is_node);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 219").trim_indent()).todo!("translate CallExpression at Kotlin line 223");
    }

    pub fn is_node_input(&self) {
        assert_false(create_schema("input I { empty: Int }".to_owned()).typedef("I".to_owned()).is_node);
    }

    pub fn is_connection_object(&self) {
        assert_false(create_schema("type O { empty: Int }".to_owned()).typedef("O".to_owned()).is_connection);
        assert_false(create_schema("type PagedConnection { empty: Int }".to_owned()).typedef("PagedConnection".to_owned()).is_connection);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 245").trim_indent()).todo!("translate CallExpression at Kotlin line 249");
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 254").trim_indent()).todo!("translate CallExpression at Kotlin line 258");
    }

    pub fn is_connection_scalar(&self) {
        assert_false(create_schema("scalar S".to_owned()).typedef("S".to_owned()).is_connection);
        assert_false(create_schema("scalar PagedConnection".to_owned()).typedef("PagedConnection".to_owned()).is_connection);
    }

    pub fn is_connection_enum(&self) {
        assert_false(create_schema("enum E".to_owned()).typedef("E".to_owned()).is_connection);
        assert_false(create_schema("enum PagedConnection".to_owned()).typedef("PagedConnection".to_owned()).is_connection);
    }

    pub fn is_connection_interface(&self) {
        assert_false(create_schema("interface I { empty: Int }".to_owned()).typedef("I".to_owned()).is_connection);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent()).todo!("translate CallExpression at Kotlin line 290");
        assert!(create_schema("interface PagedConnection { empty: Int }".to_owned()).typedef("PagedConnection".to_owned()).is_connection);
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 299").trim_indent()).todo!("translate CallExpression at Kotlin line 303");
    }

    pub fn is_connection_input(&self) {
        assert_false(create_schema("input I { empty: Int }".to_owned()).typedef("I".to_owned()).is_connection);
    }

    pub fn has_reflected_type(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 316").trim_indent()).todo!("translate CallExpression at Kotlin line 324");
    }

    pub fn kotlin_type_string_lists_and_nulls(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 338").trim_indent()).todo!("translate CallExpression at Kotlin line 347");
    }

    pub fn kotlin_type_string_scalars(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 360").trim_indent()).todo!("translate CallExpression at Kotlin line 367");
    }

    pub fn viaduct_base_type_mapper_provides_default_oss_behavior(&self) {
        let schema = create_schema("type TestType { field: String }".to_owned());
        let viaduct_mapper = ViaductBaseTypeMapper::new(schema);
        let variance = viaduct_mapper.get_input_variance_for_object();
        assert!(variance != None);
        assert!(variance == kotlinx.metadata.km_variance.invariant);
        let type_expr = schema.field("TestType".to_owned(), "field".to_owned()).type_;
        let result = viaduct_mapper.map_base_type(type_expr, viaduct.codegen.utils.KmName::new("test".to_owned()), None, false);
        assert!(result == None);
    }

    pub fn viaduct_base_type_mapper_get_additional_type_mapping_returns_empty_map(&self) {
        let mapper = ViaductBaseTypeMapper::new(ViaductSchema::empty);
        let mappings = mapper.get_additional_type_mapping();
        assert!(mappings.is_empty());
    }

    pub fn viaduct_base_type_mapper_get_global_id_type_returns_correct_type(&self) {
        let mapper = ViaductBaseTypeMapper::new(ViaductSchema::empty);
        let global_id_type = mapper.get_global_id_type();
        assert!(global_id_type == JavaBinaryName::new("viaduct.api.globalid.GlobalID".to_owned()));
    }

    pub fn viaduct_base_type_mapper_use_global_id_type_alias_returns_false(&self) {
        let mapper = ViaductBaseTypeMapper::new(ViaductSchema::empty);
        let uses_alias = mapper.use_global_id_type_alias();
        assert_false(uses_alias);
    }

    pub fn viaduct_base_type_mapper_add_schema_grt_reference_handles_object_types(&self) {
        let schema = create_schema("type TestObject { field: String }".to_owned());
        let mapper = ViaductBaseTypeMapper::new(schema);
        let builder = KmClassFilesBuilder::new();
        let object_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 431");
        let fqn = KmName::new("test/TestObject".to_owned());
        mapper.add_schema_grt_reference(object_def, fqn, builder);
    }

    pub fn viaduct_base_type_mapper_add_schema_grt_reference_handles_interface_types(&self) {
        let schema = create_schema("interface TestInterface { field: String }".to_owned());
        let mapper = ViaductBaseTypeMapper::new(schema);
        let builder = KmClassFilesBuilder::new();
        let interface_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 443");
        let fqn = KmName::new("test/TestInterface".to_owned());
        mapper.add_schema_grt_reference(interface_def, fqn, builder);
    }

    pub fn viaduct_base_type_mapper_add_schema_grt_reference_handles_union_types(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 453").trim_indent());
        let mapper = ViaductBaseTypeMapper::new(schema);
        let builder = KmClassFilesBuilder::new();
        let union_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 461");
        let fqn = KmName::new("test/TestUnion".to_owned());
        mapper.add_schema_grt_reference(union_def, fqn, builder);
    }

    pub fn viaduct_base_type_mapper_add_schema_grt_reference_handles_input_types(&self) {
        let schema = create_schema("input TestInput { field: String }".to_owned());
        let mapper = ViaductBaseTypeMapper::new(schema);
        let builder = KmClassFilesBuilder::new();
        let input_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 473");
        let fqn = KmName::new("test/TestInput".to_owned());
        mapper.add_schema_grt_reference(input_def, fqn, builder);
    }

    pub fn viaduct_base_type_mapper_add_schema_grt_reference_handles_enum_types(&self) {
        let schema = create_schema("enum TestEnum { VALUE_A, VALUE_B }".to_owned());
        let mapper = ViaductBaseTypeMapper::new(schema);
        let builder = KmClassFilesBuilder::new();
        let enum_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 485");
        let fqn = KmName::new("test/TestEnum".to_owned());
        mapper.add_schema_grt_reference(enum_def, fqn, builder);
    }

    pub fn hash_for_sharding_returns_non_negative_hash(&self) {
        let schema = create_schema("type TestType { field: String }".to_owned());
        let type_def = schema.typedef("TestType".to_owned());
        let hash = type_def.hash_for_sharding();
        assert!(hash >= 0);
    }

    pub fn hash_for_sharding_handles_negative_hash_codes(&self) {
        let schema = create_schema("type TestType { field: String }".to_owned());
        let type_def = schema.typedef("TestType".to_owned());
        let hash1 = type_def.hash_for_sharding();
        let hash2 = type_def.hash_for_sharding();
        assert!(hash1 == hash2);
        assert!(hash1 >= 0);
    }

    pub fn object_is_eligible_returns_true_for_query_and_mutation(&self) {
        let schema = create_schema("type TestQuery { field: String }".to_owned());
        let test_obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 520");
        assert!(test_obj.is_eligible(ViaductBaseTypeMapper::new(schema)));
    }

    pub fn object_is_eligible_returns_false_for_paged_connection_types(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 529").trim_indent());
        let connection_obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 535");
        assert_false(connection_obj.is_eligible(ViaductBaseTypeMapper::new(schema)));
    }

    pub fn interface_no_args_anywhere_returns_true_when_no_args_in_interface_or_implementations(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 542").trim_indent());
        let interface_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 548");
        assert!(interface_def.no_args_anywhere("field".to_owned()));
    }

    pub fn interface_no_args_anywhere_returns_false_when_interface_field_has_args(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 555").trim_indent());
        let interface_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 561");
        assert_false(interface_def.no_args_anywhere("field".to_owned()));
    }

    pub fn interface_no_args_anywhere_returns_false_when_implementation_adds_args(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 568").trim_indent());
        let interface_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 574");
        assert_false(interface_def.no_args_anywhere("field".to_owned()));
    }

    pub fn has_viaduct_default_value_returns_true_for_nullable_fields(&self) {
        let schema = create_schema("type TestType { nullableField: String }".to_owned());
        let field = schema.field("TestType".to_owned(), "nullableField".to_owned());
        assert!(field.has_viaduct_default_value);
    }

    pub fn has_viaduct_default_value_returns_false_for_non_nullable_fields(&self) {
        let schema = create_schema("type TestType { nonNullField: String! }".to_owned());
        let field = schema.field("TestType".to_owned(), "nonNullField".to_owned());
        assert_false(field.has_viaduct_default_value);
    }

    pub fn viaduct_default_value_returns_null_for_nullable_non_list_fields(&self) {
        let schema = create_schema("type TestType { nullableField: String }".to_owned());
        let field = schema.field("TestType".to_owned(), "nullableField".to_owned());
        assert_null(field.viaduct_default_value);
    }

    pub fn viaduct_default_value_returns_empty_list_for_nullable_list_fields_in_object_types(&self) {
        let schema = create_schema("type TestType { listField: [String] }".to_owned());
        let field = schema.field("TestType".to_owned(), "listField".to_owned());
        let default_value = field.viaduct_default_value;
        assert!(todo!("translate IsExpression at Kotlin line 608"));
        assert!((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 609")).is_empty());
    }

    pub fn viaduct_default_value_throws_exception_for_non_nullable_fields(&self) {
        let schema = create_schema("type TestType { nonNullField: String! }".to_owned());
        let field = schema.field("TestType".to_owned(), "nonNullField".to_owned());
        todo!("translate CallExpression at Kotlin line 617");
    }

    pub fn viaduct_default_value_returns_null_for_nullable_fields_in_input_types(&self) {
        let schema = create_schema("input TestInput { nullableField: String }".to_owned());
        let field = schema.field("TestInput".to_owned(), "nullableField".to_owned());
        assert_null(field.viaduct_default_value);
    }

    pub fn km_type_with_use_schema_value_type_returns_value_class_for_eligible_objects(&self) {
        let schema = create_schema("type TestObject { field: String }".to_owned());
        let field = schema.field("TestObject".to_owned(), "field".to_owned());
        let km_type = field.km_type(KmName::new("pkg".to_owned()), ViaductBaseTypeMapper::new(schema), false, true);
        assert!(km_type.classifier.to_string().contains("String".to_owned()));
    }

    pub fn km_type_resolves_top_level_value_types_without_nested_value_collision(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 644").trim_indent());
        let field = schema.field("TestObject".to_owned(), "value".to_owned());
        let base_km_type = field.km_type(KmName::new("pkg".to_owned()), ViaductBaseTypeMapper::new(schema), false);
        let value_km_type = field.km_type(KmName::new("pkg".to_owned()), ViaductBaseTypeMapper::new(schema), false, true);
        assert_eq!("Class(name=pkg/Value)".to_owned(), base_km_type.classifier.to_string());
        assert_eq!("Class(name=pkg/Value)".to_owned(), value_km_type.classifier.to_string());
    }

    pub fn object_is_eligible_returns_true_for_regular_objects(&self) {
        let schema = create_schema("type RegularObject { field: String }".to_owned());
        let obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 662");
        assert!(obj.is_eligible(ViaductBaseTypeMapper::new(schema)));
    }

    pub fn object_is_eligible_returns_false_for_objects_in_native_graph_ql_type_to_km_name(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 672").trim_indent());
        let connection_obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 678");
        assert_false(connection_obj.is_eligible(ViaductBaseTypeMapper::new(schema)));
    }

    pub fn is_paged_connection_returns_true_for_objects_implementing_paged_connection(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 685").trim_indent());
        let connection_obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 691");
        assert!(connection_obj.is_paged_connection);
    }

    pub fn is_paged_connection_returns_false_for_regular_objects(&self) {
        let schema = create_schema("type RegularObject { field: String }".to_owned());
        let obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 698");
        assert_false(obj.is_paged_connection);
    }

    pub fn path_from_query_root_returns_empty_list_for_query_type(&self) {
        let schema = create_schema("extend type Query { x: Int }".to_owned());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let query_type = todo!("translate PostfixExpression at Kotlin line 707");
        assert_eq!(vec![], query_type.path_from_query_root(reverse_schema, query_type));
    }

    pub fn path_from_query_root_returns_null_for_mutation_type(&self) {
        let schema = create_schema("".to_owned());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let mutation_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 716");
        assert_null(mutation_type.path_from_query_root(reverse_schema, todo!("translate PostfixExpression at Kotlin line 718")));
    }

    pub fn path_from_query_root_returns_null_for_non_root_types(&self) {
        let schema = create_schema("type User { name: String }".to_owned());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 725");
        assert_null(user_type.path_from_query_root(reverse_schema, todo!("translate PostfixExpression at Kotlin line 727")));
    }

    pub fn path_from_query_root_returns_path_for_namespace_type_reachable_from_query(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 733").trim_indent());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let factories_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 741");
        assert_eq!(vec!["_factories".to_owned()], factories_type.path_from_query_root(reverse_schema, todo!("translate PostfixExpression at Kotlin line 743")));
    }

    pub fn path_from_query_root_returns_path_through_nested_namespace_types(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 749").trim_indent());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let product_factory = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 758");
        assert_eq!(vec!["_factories".to_owned(), "products".to_owned()], product_factory.path_from_query_root(reverse_schema, todo!("translate PostfixExpression at Kotlin line 760")));
    }

    pub fn path_from_query_root_returns_null_for_namespace_type_reachable_only_from_mutation(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 766").trim_indent());
        let reverse_schema = ViaductReverseSchema::from(schema);
        let mutation_factory = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 774");
        assert_null(mutation_factory.path_from_query_root(reverse_schema, todo!("translate PostfixExpression at Kotlin line 776")));
    }
}
