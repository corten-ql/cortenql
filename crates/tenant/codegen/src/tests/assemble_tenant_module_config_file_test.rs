// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/AssembleTenantModuleConfigFileTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 17
pub struct AssembleTenantModuleConfigFileTest {
    temp_dir: File,
}

impl AssembleTenantModuleConfigFileTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 18") }
    }

    fn descriptor_dir(&self) -> File { File::new(self.temp_dir, "descriptors".to_owned())::todo!("translate CallExpression at Kotlin line 21") }

    fn output_dir(&self) -> File { File::new(self.temp_dir, "output".to_owned()) }

    fn run_cli(&self, descriptors: File, tenant_pkg: String, tenant_package_prefix: Option<String>, executor_factory: String, api_name: String, out: File, schema_binary: Option<File>, schema_files: Vec<File>, schema_root: Option<File>, forbidden_selection_directives: Vec<String>, tenant_metadata: Option<String>, generator_plugin_id: String) {
        let args = vec!["--descriptor-dir".to_owned(), descriptors.absolute_path, "--tenant-package".to_owned(), tenant_pkg, "--executor-factory".to_owned(), executor_factory, "--api-name".to_owned(), api_name, "--generator-plugin-id".to_owned(), generator_plugin_id, "--output-dir".to_owned(), out.absolute_path];
        if tenant_package_prefix != None {
            args += vec!["--tenant-package-prefix".to_owned(), tenant_package_prefix];
        };
        if tenant_metadata != None {
            let metadata_file = File::new(self.temp_dir, "tenant-metadata.json".to_owned())::todo!("translate CallExpression at Kotlin line 57");
            args += vec!["--tenant-metadata-file".to_owned(), metadata_file.absolute_path];
        };
        if schema_binary != None {
            args += vec!["--schema-binary".to_owned(), schema_binary.absolute_path];
        };
        if schema_files.is_not_empty() {
            args += vec!["--schema-files".to_owned(), schema_files.todo!("translate CallExpression at Kotlin line 64")];
        };
        todo!("translate SafeQualifiedExpression at Kotlin line 66");
        forbidden_selection_directives.todo!("translate CallExpression at Kotlin line 67");
        AssembleTenantModuleConfigFile::new()::main(args);
    }

    fn schema_file(&self, sdl: String) -> File { File::new(self.temp_dir, "schema.graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 71") }

    fn source_schema_file(&self, relative_path: String, sdl: String) -> File { File::new(self.temp_dir, relative_path)::todo!("translate CallExpression at Kotlin line 77") }

    fn schema_binary_file(&self, schema_files: File) -> File { File::new(self.temp_dir, "schema.bgql".to_owned())::todo!("translate CallExpression at Kotlin line 83") }

    fn cross_tenant_local_descriptor(&self) -> File { descriptor_dir().todo!("translate CallExpression at Kotlin line 88") }

    fn tenant_local_source_schemas(&self) -> Vec<File> { vec![source_schema_file("build/viaduct/centralSchema/partition/feature/graphql/schema.graphqls".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 116").trim_indent()), source_schema_file("build/viaduct/centralSchema/partition/other/graphql/schema.graphqls".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 131").trim_indent())] }

    fn run_cli_with_schema(&self, descriptors: File, out: File, schema: File) {
        run_cli(descriptors, out, vec![schema], schema_binary_file(schema));
    }

    fn ownership_descriptors(&self) -> File { descriptor_dir().todo!("translate CallExpression at Kotlin line 153") }

    fn read_registry(&self) -> ExecutionRegistryConfigFile { output_dir().resolve(todo!("translate StringTemplateExpression at Kotlin line 169")).input_stream().use_(todo!("translate CallableReferenceExpression at Kotlin line 170")) }

    pub fn file_assembly_applies_tenant_metadata_to_every_field_and_node(&self) {
        run_cli(ownership_descriptors(), todo!("translate StringTemplateExpression at Kotlin line 176"));
        let registry = read_registry();
        assert_eq!("feature".to_owned(), registry.tenant_name);
        assert_eq!("kotlin".to_owned(), registry.api_name);
        assert_eq!("com.example.feature.ExampleExecutorFactory".to_owned(), registry.executor_factory);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 182")), registry.nodes.single().tenant_api_data["tenantMetadata".to_owned()]);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 183")), registry.fields.single().tenant_api_data["tenantMetadata".to_owned()]);
    }

    pub fn file_assembly_records_unknown_ownership_with_absent_or_empty_metadata(&self) {
        vec![None, "{}".to_owned()].todo!("translate CallExpression at Kotlin line 188");
    }

    pub fn file_assembly_rejects_metadata_that_is_not_a_map_of_strings(&self) {
        vec!["[]".to_owned(), "null".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 200"), todo!("translate StringTemplateExpression at Kotlin line 200"), todo!("translate StringTemplateExpression at Kotlin line 200")].todo!("translate CallExpression at Kotlin line 200");
    }

    pub fn file_assembly_rejects_invalid_json_and_duplicate_names(&self) {
        vec!["{".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 210")].todo!("translate CallExpression at Kotlin line 210");
    }

    pub fn writes_output_file_under_meta_inf_viaduct_modules_with_tenant_package_name(&self) {
        let out = output_dir();
        run_cli(out);
        let output_file = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 222"));
        assert!(output_file.exists(), todo!("translate StringTemplateExpression at Kotlin line 223"));
    }

    pub fn output_json_contains_empty_registry_when_no_descriptors_present(&self) {
        let out = output_dir();
        run_cli(out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 231")).read_text();
        assert!(json.contains("\"nodes\"".to_owned()), json);
        assert!(json.contains("\"fields\"".to_owned()), json);
    }

    pub fn output_json_contains_executor_factory_from_cli_arg(&self) {
        let out = output_dir();
        run_cli("com.example.MyExecutorFactory".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 241")).read_text();
        assert!(json.contains("com.example.MyExecutorFactory".to_owned()), json);
    }

    pub fn output_json_contains_version_and_executor_factory_fields(&self) {
        let out = output_dir();
        run_cli("com.example.feature.ExampleExecutorFactory".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 250")).read_text();
        assert!(json.contains("\"version\"".to_owned()), json);
        assert!(json.contains("\"executorFactory\"".to_owned()), json);
        assert!(json.contains("\"tenantName\"".to_owned()), json);
        assert!(json.contains("feature".to_owned()), json);
    }

    pub fn output_json_records_the_kotlin_api_name(&self) {
        let out = output_dir();
        run_cli("kotlin".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 262")).read_text();
        assert!(json.contains("\"apiName\" : \"kotlin\"".to_owned()), json);
    }

    pub fn generator_path_is_independent_of_api_name_and_executor_factory(&self) {
        let out = output_dir();
        run_cli("com.example.SomeRenamedFactory".to_owned(), "java".to_owned(), out);
        let json = out.resolve("viaduct/execution-manifest/module/feature/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.feature.json".to_owned()).read_text();
        assert!(json.contains("\"apiName\" : \"java\"".to_owned()), json);
        assert!(json.contains("com.example.SomeRenamedFactory".to_owned()), json);
    }

    pub fn rejects_a_versioned_plugin_marker_coordinate(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 278");
        assert!(todo!("translate PostfixExpression at Kotlin line 281").contains("versionless Gradle plugin marker coordinate".to_owned()), exception.message);
    }

    pub fn versionless_marker_coordinate_is_written_to_json_with_a_literal_plugin_id_in_the_resource_path(&self) {
        let plugin_id = "dev.example.supplemental-plugin".to_owned();
        let api_name = format!("{}:{}.gradle.plugin", plugin_id, plugin_id);
        run_cli(api_name, plugin_id);
        let output = output_dir().resolve(format!("viaduct/execution-manifest/module/feature/generated/{}/com.example.feature.json", plugin_id));
        let config = output.input_stream().use_(todo!("translate CallableReferenceExpression at Kotlin line 291"));
        assert_eq!(api_name, config.api_name);
    }

    pub fn accepts_api_name_with_underscores_and_digits(&self) {
        let out = output_dir();
        run_cli("builtin_query_node2".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 300")).read_text();
        assert!(json.contains("\"apiName\" : \"builtin_query_node2\"".to_owned()), json);
    }

    pub fn output_json_contains_slash_separated_tenant_module_name_derived_from_package_prefix(&self) {
        let out = output_dir();
        run_cli("com.example.presentation.pdp.stays".to_owned(), "com.example".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 313")).read_text();
        assert!(json.contains("\"tenantName\" : \"presentation/pdp/stays\"".to_owned()), json);
    }

    pub fn root_module_config_retains_the_package_identity_when_package_matches_prefix(&self) {
        let out = output_dir();
        run_cli("com.example".to_owned(), "com.example".to_owned(), out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 322")).read_text();
        assert!(json.contains("\"tenantName\" : \"com/example\"".to_owned()), json);
    }

    pub fn output_json_includes_node_entry_assembled_from_descriptor(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "ExampleResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 330").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 348")).read_text();
        assert!(json.contains("ExampleNodeResolver".to_owned()), json);
        assert!(json.contains("ExampleNode".to_owned()), json);
        assert!(json.contains("\"typeName\"".to_owned()), json);
    }

    pub fn output_json_includes_field_entry_assembled_from_descriptor(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 358").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 377")).read_text();
        assert!(json.contains("ExampleNameResolver".to_owned()), json);
        assert!(json.contains("\"fieldName\"".to_owned()), json);
        assert!(json.contains("\"name\"".to_owned()), json);
    }

    pub fn descriptors_from_multiple_files_are_merged_into_single_registry(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "AResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 387"));
        File::new(descriptors, "BResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 390"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 395")).read_text();
        assert!(json.contains("ANodeResolver".to_owned()), json);
        assert!(json.contains("BNodeResolver".to_owned()), json);
    }

    pub fn non_json_files_in_descriptor_dir_are_ignored(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "something.txt".to_owned())::write_text("not json".to_owned());
        File::new(descriptors, "MyResolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 405"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 410")).read_text();
        assert_false(json.contains("something.txt".to_owned()), json);
    }

    pub fn output_dir_is_created_if_it_does_not_exist(&self) {
        let out = File::new(self.temp_dir, "nonexistent/deeply/nested/output".to_owned());
        assert_false(out.exists());
        run_cli(out);
        let output_file = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 420"));
        assert!(output_file.exists(), "Expected output file to be created even in non-existent nested dir".to_owned());
    }

    pub fn descriptors_in_subdirectories_are_included(&self) {
        let descriptors = descriptor_dir();
        let sub_dir = File::new(descriptors, "com/example/feature/resolvers".to_owned())::todo!("translate CallExpression at Kotlin line 427");
        File::new(sub_dir, "ExampleNodeResolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 429"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 434")).read_text();
        assert!(json.contains("ExampleNode".to_owned()), json);
    }

    pub fn resolver_class_names_are_preserved_in_output(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "ExampleResolvers.json".to_owned())::write_text("{\"nodes\": [{\"attribution\":\"A\",\"implFqn\":\"com.example.resolvers.AResolver\",\"isBatching\":false,\"isSelective\":false,\"resolverBaseClass\":\"com.example.bases.A\",\"typeName\":\"A\"}],\"fields\":[],\"grtPackagePrefix\":\"viaduct.api.grts\"}".to_owned());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 447")).read_text();
        assert!(json.contains("com.example.resolvers.AResolver".to_owned()), json);
    }

    pub fn bootstrap_class_is_present_in_output_when_descriptor_file_contains_bootstrap_class(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FeatureTenantBootstrapper.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 455"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 460")).read_text();
        assert!(json.contains("com.example.feature.FeatureTenantBootstrapper".to_owned()), json);
        assert!(json.contains("bootstrapClass".to_owned()), json);
    }

    pub fn bootstrap_class_is_absent_from_output_when_no_descriptor_contains_bootstrap_class(&self) {
        let out = output_dir();
        run_cli(out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 470")).read_text();
        assert_false(json.contains("bootstrapClass".to_owned()), json);
    }

    pub fn throws_when_two_descriptor_files_both_contain_bootstrap_class(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "BootstrapperA.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 478"));
        File::new(descriptors, "BootstrapperB.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 481"));
        let exception = todo!("translate CallExpression at Kotlin line 484");
        assert!(todo!("translate PostfixExpression at Kotlin line 487").contains("at most one".to_owned()), exception.message);
    }

    pub fn named_fragments_are_carried_to_the_registry_for_runtime_operation_resolution(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 494"));
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 497"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 502")).read_text();
        assert!(json.contains("\"namedFragments\"".to_owned()), json);
        assert!(json.contains("fragment AFields on A { id }".to_owned()), json);
    }

    pub fn named_fragment_spread_is_appended_into_object_selections_at_assembly_time(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldAndFragments.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 513").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 537")).read_text();
        assert!(json.contains("fragment UserFields on User { id name }".to_owned()), json);
    }

    pub fn named_fragment_spread_is_appended_into_query_selections_at_assembly_time(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragAndQuery.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 545").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 569")).read_text();
        assert!(json.contains("fragment ViewerFields on Query { viewer { name } }".to_owned()), json);
    }

    pub fn named_fragment_from_one_descriptor_is_inlined_into_field_selections_from_another_descriptor(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 577"));
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 580"));
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 585")).read_text();
        assert!(json.contains("fragment AFields on A { id }".to_owned()), json);
    }

    pub fn fragment_without_matching_spread_is_not_appended_into_selections(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "UnusedFrag.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 593").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 617")).read_text();
        assert_false(json.contains("...UnusedFrag".to_owned()), json);
        assert!(json.contains("fragment UnusedFrag on User { email }".to_owned()), json);
    }

    pub fn entry_fragment_named___is_renamed_to_main_when_named_fragments_are_appended(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "UnderscoreEntry.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 629").trim_indent());
        let out = output_dir();
        run_cli(descriptors, out);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 653")).read_text();
        assert!(json.contains("fragment Main on User".to_owned()), format!("entry fragment should be renamed to Main: {}", json));
        assert_false(json.contains("fragment _ on".to_owned()), format!("_ entry fragment should have been renamed: {}", json));
        assert!(json.contains("fragment UserFields on User { id name }".to_owned()), json);
    }

    pub fn duplicate_graph_ql_fragment_names_across_descriptors_fail_at_assembly(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragA.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 663"));
        File::new(descriptors, "FragB.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 666"));
        let exception = todo!("translate CallExpression at Kotlin line 668");
        assert!(todo!("translate PostfixExpression at Kotlin line 671").contains("UserFields".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 672").contains("Duplicate".to_owned()), exception.message);
    }

    pub fn rss_local_fragment_name_conflicting_with_graph_ql_fragment_name_fails_at_assembly(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 679").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 700");
        assert!(todo!("translate PostfixExpression at Kotlin line 703").contains("SharedName".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 704").contains("conflicts".to_owned()), exception.message);
    }

    pub fn schema_files_validate_rss_object_selections_against_schema_valid_fields_pass(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 711").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn schema_files_validate_without_schema_binary(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 739").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli(descriptors, output_dir(), vec![schema]);
    }

    pub fn schema_files_reject_rss_object_selections_referencing_unknown_field(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 768").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 789");
        assert!(todo!("translate PostfixExpression at Kotlin line 792").contains("RSS validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 794").contains("missing field or type in your tenant's compilation schema".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 795").contains("tenant-compilation-schemas".to_owned()), exception.message);
    }

    pub fn schema_binary_rejects_rss_object_selections_referencing_tenant_local_field_from_another_tenant(&self) {
        let descriptors = cross_tenant_local_descriptor();
        let source_schemas = tenant_local_source_schemas();
        let schema = schema_file(source_schemas.join_to_string("\n".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 802")));
        let schema_binary = schema_binary_file(source_schemas.to_typed_array());
        let exception = todo!("translate CallExpression at Kotlin line 804");
        assert!(todo!("translate PostfixExpression at Kotlin line 812").contains("RSS validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 813").contains("User.tenantLocalFromOther".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 814").contains("owned by other".to_owned()), exception.message);
    }

    pub fn schema_files_reject_rss_object_selections_referencing_tenant_local_field_from_another_tenant(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 819");
        assert!(todo!("translate PostfixExpression at Kotlin line 826").contains("RSS validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 827").contains("User.tenantLocalFromOther".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 828").contains("owned by other".to_owned()), exception.message);
    }

    pub fn rooted_schema_enforces_tenant_local_field_ownership_during_module_config_assembly(&self) {
        let schemas = tenant_local_source_schemas().todo!("translate CallExpression at Kotlin line 833");
        let descriptors = cross_tenant_local_descriptor();
        let exception = todo!("translate CallExpression at Kotlin line 838");
        assert!(todo!("translate PostfixExpression at Kotlin line 845").contains("RSS validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 846").contains("User.tenantLocalFromOther".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 847").contains("owned by other".to_owned()), exception.message);
        run_cli(descriptors, "com.example.other".to_owned(), schemas, self.temp_dir);
        assert!(output_dir().resolve("viaduct/execution-manifest/module/other/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.other.json".to_owned()).exists());
    }

    pub fn rooted_schema_accepts_plugin_scalar_directive_values_during_module_config_assembly(&self) {
        let plugin = source_schema_file("viaduct/schema/plugin/dev.example.fixture/source/directives.graphqls".to_owned(), "scalar FixtureJson\ndirective @fixture(payload: FixtureJson) on OBJECT".to_owned());
        let module = source_schema_file("viaduct/schema/module/feature/source/schema.graphqls".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 862").trim_indent());
        run_cli(vec![plugin, module], self.temp_dir);
        assert!(output_dir().resolve("viaduct/execution-manifest/module/feature/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.feature.json".to_owned()).exists());
    }

    pub fn schema_files_reject_a_variable_under_a_parent_field_from_a_cross_leaf_named_fragment(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 877").trim_indent());
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 898"));
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 901").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 908");
        assert!(todo!("translate PostfixExpression at Kotlin line 911").contains("RSS validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 912").contains(todo!("translate StringTemplateExpression at Kotlin line 912")), exception.message);
    }

    pub fn schema_files_validate_cross_leaf_named_fragment_spread_after_assembly(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 919").trim_indent());
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 940"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let out = output_dir();
        run_cli_with_schema(descriptors, out, schema);
        let json = out.resolve(todo!("translate StringTemplateExpression at Kotlin line 946")).read_text();
        assert!(json.contains("fragment UserFields on User { id name }".to_owned()), json);
    }

    pub fn schema_files_reject_cross_leaf_named_fragment_that_references_unknown_field(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FieldResolvers.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 954").trim_indent());
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 975"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 978");
        assert!(todo!("translate PostfixExpression at Kotlin line 983").contains("@GraphQLFragment validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 984").contains("bogusField".to_owned()), exception.message);
    }

    pub fn schema_files_reject_object_value_fragment_on_the_wrong_parent_type(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 991").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String } type Photo { url: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1012");
        assert!(todo!("translate PostfixExpression at Kotlin line 1015").contains("must be on the parent type (User)".to_owned()), exception.message);
    }

    pub fn schema_files_reject_query_value_fragment_not_on_the_root_query_type(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1022").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1043");
        assert!(todo!("translate PostfixExpression at Kotlin line 1046").contains("must be on the root query type (Query)".to_owned()), exception.message);
    }

    pub fn schema_files_reject_mutation_resolver_that_sets_object_value_fragment(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1053").trim_indent());
        let schema = schema_file("type Query { viewer: User } type Mutation { createUser: User } type User { id: ID }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1076");
        assert!(todo!("translate PostfixExpression at Kotlin line 1079").contains("should not set objectValueFragment".to_owned()), exception.message);
    }

    pub fn schema_files_accept_valid_object_and_query_fragments_on_the_correct_types(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1086").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn omitting_schema_files_skips_schema_validation_even_for_invalid_selections(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1118").trim_indent());
        run_cli(descriptors, output_dir());
    }

    pub fn schema_files_validate_a_valid_named_operation(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1145").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn assembly_rejects_defer_in_required_selection_sets(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Resolver.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1160").trim_indent());
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1176").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 1183");
        assert!(todo!("translate PostfixExpression at Kotlin line 1187").contains("RSS validation failed at assembly".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1188").contains("NameResolver (User.name)".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1189").contains("@defer is not allowed in required selection sets.".to_owned()), exception.message);
    }

    pub fn assembly_rejects_defer_in_a_named_fragment_referenced_by_a_query(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1196").trim_indent());
        File::new(descriptors, "Fragments.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1203").trim_indent());
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1210").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 1216");
        assert!(todo!("translate PostfixExpression at Kotlin line 1220").contains("@GraphQLOperation validation failed at assembly".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1221").contains("com.example.feature.UserQuery".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1222").contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1223").contains("in fragment 'UserFields'".to_owned()), exception.message);
    }

    pub fn assembly_rejects_defer_in_a_named_fragment_referenced_by_a_mutation(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1230").trim_indent());
        File::new(descriptors, "Fragments.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1237").trim_indent());
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1244").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 1251");
        assert!(todo!("translate PostfixExpression at Kotlin line 1255").contains("@GraphQLOperation validation failed at assembly".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1256").contains("com.example.feature.UserMutation".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1257").contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1258").contains("in fragment 'UserFields'".to_owned()), exception.message);
    }

    pub fn forbidden_selection_directive_rejects_a_named_operation_selecting_a_field_carrying_the_directive(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1265").trim_indent());
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1272").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 1278");
        assert!(todo!("translate PostfixExpression at Kotlin line 1281").contains("@GraphQLOperation validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1282").contains("User.tombstonedName".to_owned()), exception.message);
    }

    pub fn forbidden_selection_directive_rejects_a_named_fragment_selecting_a_field_carrying_the_directive(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1289"));
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1292").trim_indent());
        let exception = todo!("translate CallExpression at Kotlin line 1298");
        assert!(todo!("translate PostfixExpression at Kotlin line 1301").contains("@GraphQLFragment validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1302").contains("User.tombstonedName".to_owned()), exception.message);
    }

    pub fn named_operation_and_fragment_selecting_a_field_carrying_the_directive_pass_when_none_are_forbidden(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1309").trim_indent());
        let schema = schema_file(todo!("translate StringTemplateExpression at Kotlin line 1316").trim_indent());
        run_cli(descriptors, output_dir(), vec![schema]);
    }

    pub fn schema_files_fail_a_named_operation_with_an_unknown_field(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1329").trim_indent());
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1336");
        assert!(todo!("translate PostfixExpression at Kotlin line 1339").contains("@GraphQLOperation validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1340").contains("notAField".to_owned()), exception.message);
    }

    pub fn schema_files_fail_a_mutation_operation_declared_as_a_query(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1347").trim_indent());
        let schema = schema_file("type Query { viewer: User } type Mutation { touch: Boolean } type User { id: ID }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1354");
        assert!(todo!("translate PostfixExpression at Kotlin line 1357").contains("@GraphQLOperation validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1358").contains("QueryFromAnnotation".to_owned()), exception.message);
    }

    pub fn schema_files_validate_a_standalone_named_fragment_that_nothing_spreads(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1365"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn schema_files_reject_a_standalone_named_fragment_referencing_an_unknown_field(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1376"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1379");
        assert!(todo!("translate PostfixExpression at Kotlin line 1382").contains("@GraphQLFragment validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1383").contains("notAField".to_owned()), exception.message);
    }

    pub fn schema_files_reject_a_standalone_named_fragment_on_an_unknown_type(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1390"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1393");
        assert!(todo!("translate PostfixExpression at Kotlin line 1396").contains("@GraphQLFragment validation failed".to_owned()), exception.message);
    }

    pub fn schema_files_validate_a_standalone_named_fragment_spreading_a_cross_leaf_named_fragment(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Outer.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1403"));
        File::new(descriptors, "Inner.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1406"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn schema_files_reject_named_fragment_whose_grt_type_argument_differs_from_its_type_condition(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1417"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 1420");
        assert!(todo!("translate PostfixExpression at Kotlin line 1423").contains("@GraphQLFragment validation failed".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1424").contains("FragmentFromAnnotation<Query>".to_owned()), exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 1425").contains("on type 'User'".to_owned()), exception.message);
    }

    pub fn schema_files_accept_named_fragment_whose_grt_type_argument_matches_its_type_condition(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1432"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }

    pub fn schema_files_validate_a_named_operation_spreading_a_cross_leaf_named_fragment(&self) {
        let descriptors = descriptor_dir();
        File::new(descriptors, "Operations.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1443").trim_indent());
        File::new(descriptors, "FragmentDefs.json".to_owned())::write_text(todo!("translate StringTemplateExpression at Kotlin line 1450"));
        let schema = schema_file("type Query { viewer: User } type User { id: ID name: String }".to_owned());
        run_cli_with_schema(descriptors, output_dir(), schema);
    }
}
