// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/AssembleTenantModuleConfigJarTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;

// Kotlin line 17
pub struct AssembleTenantModuleConfigJarTest {
    temp_dir: File,
}

impl AssembleTenantModuleConfigJarTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 18") }
    }

    fn descriptor_jar(&self, name: String, entries: HashMap<String, String>) -> File {
        let jar_file = File::new(self.temp_dir, name);
        ZipOutputStream::new(jar_file.output_stream())::todo!("translate CallExpression at Kotlin line 26");
        return jar_file;
    }

    fn output_jar(&self) -> File { File::new(self.temp_dir, "module-config.jar".to_owned()) }

    fn jars_list_file(&self, jars: Vec<File>) -> File {
        let list_file = File::new(self.temp_dir, "descriptor-jars.list".to_owned());
        list_file.write_text(jars.todo!("translate CallExpression at Kotlin line 40"));
        return list_file;
    }

    fn run_cli(&self, jars: Vec<File>, tenant_pkg: String, tenant_package_prefix: Option<String>, out: File, require_non_empty: bool, api_name: String, tenant_metadata: Option<String>, generator_plugin_id: String) {
        let args = vec!["--descriptor-jars-list".to_owned(), jars_list_file(jars).absolute_path, "--tenant-package".to_owned(), tenant_pkg, "--api-name".to_owned(), api_name, "--generator-plugin-id".to_owned(), generator_plugin_id, "--output-jar".to_owned(), out.absolute_path];
        if tenant_package_prefix != None {
            args += vec!["--tenant-package-prefix".to_owned(), tenant_package_prefix];
        };
        if tenant_metadata != None {
            let metadata_file = File::new(self.temp_dir, "tenant-metadata.json".to_owned())::todo!("translate CallExpression at Kotlin line 70");
            args += vec!["--tenant-metadata-file".to_owned(), metadata_file.absolute_path];
        };
        if require_non_empty {
            args += "--require-non-empty".to_owned();
        };
        AssembleTenantModuleConfigJar::new()::main(args);
    }

    fn read_jar_entry(&self, jar_file: File, path: String) -> Option<String> {
        return JarFile::new(jar_file)::todo!("translate CallExpression at Kotlin line 83");
    }

    fn ownership_descriptor_jar(&self) -> File { descriptor_jar("ownership.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 94"))) }

    fn read_registry(&self) -> ExecutionRegistryConfigFile { require_not_null(read_jar_entry(output_jar(), todo!("translate StringTemplateExpression at Kotlin line 110"))).byte_input_stream().use_(todo!("translate CallableReferenceExpression at Kotlin line 111")) }

    pub fn jar_uses_the_explicit_generator_identity_and_preserves_the_api_name(&self) {
        run_cli(vec![], "java".to_owned(), "dev.custom.generator".to_owned());
        let path = "META-INF/viaduct/execution-manifest/module/feature/generated/dev.custom.generator/com.example.feature.json".to_owned();
        let config = require_not_null(read_jar_entry(output_jar(), path)).byte_input_stream().use_(todo!("translate CallableReferenceExpression at Kotlin line 118"));
        assert_eq!("java".to_owned(), config.api_name);
    }

    pub fn file_and_jar_assemblers_preserve_the_manifest_path_for_a_nested_module(&self) {
        let prefix = "com.example.company".to_owned();
        let tenant_package = format!("{}.features.checkout", prefix);
        let file_output = File::new(self.temp_dir, "file-output".to_owned());
        let descriptor_dir = File::new(self.temp_dir, "descriptors".to_owned())::todo!("translate CallExpression at Kotlin line 128");
        AssembleTenantModuleConfigFile::new()::main(vec!["--descriptor-dir".to_owned(), descriptor_dir.absolute_path, "--tenant-package".to_owned(), tenant_package, "--tenant-package-prefix".to_owned(), prefix, "--api-name".to_owned(), "kotlin".to_owned(), "--generator-plugin-id".to_owned(), KOTLIN_GENERATOR, "--output-dir".to_owned(), file_output.absolute_path]);
        run_cli(vec![], tenant_package, prefix);
        let file_path = file_output.walk_top_down().todo!("translate CallExpression at Kotlin line 148").relative_to(file_output).invariant_separators_path;
        assert_eq!(format!("viaduct/execution-manifest/module/features.checkout/generated/{}/{}.json", kotlin_generator, tenant_package), file_path);
        JarFile::new(output_jar())::todo!("translate CallExpression at Kotlin line 153");
    }

    pub fn applies_tenant_metadata_to_every_resolver_regardless_of_implementation_package(&self) {
        run_cli(vec![ownership_descriptor_jar()], todo!("translate StringTemplateExpression at Kotlin line 163"));
        let registry = read_registry();
        assert_eq!("feature".to_owned(), registry.tenant_name);
        assert_eq!("kotlin".to_owned(), registry.api_name);
        assert_eq!("viaduct.tenant.runtime.bootstrap.ViaductModernExecutorFactory".to_owned(), registry.executor_factory);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 170"), todo!("translate BinaryExpression at Kotlin line 170"), todo!("translate BinaryExpression at Kotlin line 170")), registry.nodes.todo!("translate CallExpression at Kotlin line 171"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 173")), registry.fields.single().tenant_api_data["tenantMetadata".to_owned()]);
    }

    pub fn empty_ownership_map_emits_explicit_unknown_for_every_entry(&self) {
        run_cli(vec![ownership_descriptor_jar()], "{}".to_owned());
        let registry = read_registry();
        (registry.nodes.todo!("translate CallExpression at Kotlin line 180") + registry.fields.todo!("translate CallExpression at Kotlin line 180")).todo!("translate CallExpression at Kotlin line 180");
    }

    pub fn omitting_ownership_emits_explicit_unknown_for_every_entry(&self) {
        run_cli(vec![ownership_descriptor_jar()]);
        let registry = read_registry();
        (registry.nodes.todo!("translate CallExpression at Kotlin line 190") + registry.fields.todo!("translate CallExpression at Kotlin line 190")).todo!("translate CallExpression at Kotlin line 190");
    }

    pub fn rejects_invalid_ownership_declarations(&self) {
        vec![todo!("translate StringTemplateExpression at Kotlin line 199"), todo!("translate StringTemplateExpression at Kotlin line 200"), todo!("translate StringTemplateExpression at Kotlin line 201"), todo!("translate StringTemplateExpression at Kotlin line 202"), todo!("translate StringTemplateExpression at Kotlin line 203"), todo!("translate StringTemplateExpression at Kotlin line 204")].todo!("translate CallExpression at Kotlin line 205");
    }

    pub fn merges_matching_descriptors_from_descriptor_jars_into_output_jar(&self) {
        let first_jar = descriptor_jar("leaf-a.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 217")));
        let second_jar = descriptor_jar("leaf-b.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 224"), todo!("translate BinaryExpression at Kotlin line 226")));
        let out = output_jar();
        run_cli(vec![first_jar, second_jar], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 234"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 236").contains("ANodeResolver".to_owned()), json);
        assert!(json.contains("BNodeResolver".to_owned()), json);
        assert_false(json.contains("IgnoredResolver".to_owned()), json);
    }

    pub fn writes_empty_jar_when_no_descriptor_entries_match_tenant_package(&self) {
        let descriptor_jar = descriptor_jar("leaf.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 246")));
        let out = output_jar();
        run_cli(vec![descriptor_jar], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 254"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 256").contains("\"version\"".to_owned()), json);
        assert!(json.contains("\"executorFactory\"".to_owned()), json);
        assert!(json.contains("\"tenantName\"".to_owned()), json);
        assert!(json.contains("\"apiName\" : \"kotlin\"".to_owned()), json);
        assert!(json.contains("feature".to_owned()), json);
        assert!(json.contains("\"nodes\"".to_owned()), json);
        assert!(json.contains("\"fields\"".to_owned()), json);
    }

    pub fn root_module_jar_retains_the_package_identity_when_package_matches_prefix(&self) {
        let out = output_jar();
        run_cli(vec![], "com.example".to_owned(), "com.example".to_owned(), out);
        let json = todo!("translate PostfixExpression at Kotlin line 270");
        assert!(json.contains("\"tenantName\" : \"com/example\"".to_owned()), json);
    }

    pub fn writes_slash_separated_tenant_module_name_derived_from_package_prefix(&self) {
        let out = output_jar();
        run_cli(vec![], "com.example.presentation.pdp.stays".to_owned(), "com.example".to_owned(), out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 284"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 286").contains("\"tenantName\" : \"presentation/pdp/stays\"".to_owned()), json);
    }

    pub fn writes_empty_registry_resource_when_descriptor_jar_list_is_empty(&self) {
        let out = output_jar();
        run_cli(vec![], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 294"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 296").contains("\"nodes\"".to_owned()), json);
        assert!(json.contains("\"fields\"".to_owned()), json);
    }

    pub fn includes_bootstrap_class_when_descriptor_jar_contains_only_tenant_bootstrap_metadata(&self) {
        let descriptor_jar = descriptor_jar("leaf.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 305")));
        let out = output_jar();
        run_cli(vec![descriptor_jar], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 313"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 315").contains("\"bootstrapClass\"".to_owned()), json);
        assert!(json.contains("FeatureTenantBootstrapper".to_owned()), json);
        assert!(json.contains("\"nodes\"".to_owned()), json);
        assert!(json.contains("\"fields\"".to_owned()), json);
    }

    pub fn named_fragments_from_descriptor_jars_are_carried_to_the_registry(&self) {
        let field_jar = descriptor_jar("leaf.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 326")));
        let out = output_jar();
        run_cli(vec![field_jar], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 333"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 335").contains("\"namedFragments\"".to_owned()), json);
        assert!(json.contains("fragment AFields on A { id }".to_owned()), json);
    }

    pub fn throws_when_require_non_empty_is_set_and_no_descriptors_match_tenant_package(&self) {
        let descriptor_jar = descriptor_jar("leaf.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 344")));
        let out = output_jar();
        let error = todo!("translate CallExpression at Kotlin line 350");
        assert!(todo!("translate PostfixExpression at Kotlin line 354").contains("com.example.feature".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 355").contains("--require-non-empty".to_owned()), error.message);
        assert_false(out.exists(), "output jar should not be written when require-non-empty fails".to_owned());
    }

    pub fn writes_registry_without_throwing_when_require_non_empty_is_set_and_descriptors_are_present(&self) {
        let descriptor_jar = descriptor_jar("leaf.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 364")));
        let out = output_jar();
        run_cli(vec![descriptor_jar], out, true);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 372"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 374").contains("ANodeResolver".to_owned()), json);
    }

    pub fn named_fragment_from_descriptor_jar_is_inlined_into_field_object_selections(&self) {
        let fragment_jar = descriptor_jar("leaf-frags.jar".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 382")));
        let out = output_jar();
        run_cli(vec![fragment_jar], out);
        let json = read_jar_entry(out, todo!("translate StringTemplateExpression at Kotlin line 389"));
        assert_not_null(json);
        assert!(todo!("translate PostfixExpression at Kotlin line 391").contains("fragment UserFields on User { id name }".to_owned()), json);
    }
}
