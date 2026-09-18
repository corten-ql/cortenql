// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/TenantModuleConfigAssembler.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_shared_bootstrap::execution_registry::ProviderVariablesAPIData;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use vd_shared_bootstrap::execution_registry::VariableProviderEntryConfig;
use vd_engine_api::document_parser::DocumentParser;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;
use crate::resolver_params::PerSourceDescriptorFile;
use crate::resolver_params::ResolverParams;
use crate::resolver_params_json_codec::ResolverParamsJsonCodec;
use crate::resolver_params::SelectionsBlock;
use crate::tenant_module_name::tenant_module_name_from_package;

// Kotlin line 31
pub struct TenantModuleConfigAssembler {
    mapper: ObjectMapper,
    codec: Inferred,
}

impl TenantModuleConfigAssembler {
    pub fn new() -> Self {
        Self { mapper: jackson_object_mapper().configure(MapperFeature::sort_properties_alphabetically, true).enable(DeserializationFeature::fail_on_reading_dup_tree_key).set_serialization_inclusion(JsonInclude::include::non_null), codec: ResolverParamsJsonCodec::new() }
    }

    pub fn read_tenant_metadata(&self, file: Option<File>) -> HashMap<String, String> {
        if file == None { return HashMap::new() };
        let metadata = self.mapper.read_tree(file);
        todo!("translate CallExpression at Kotlin line 45");
        return metadata.fields().as_sequence().todo!("translate CallExpression at Kotlin line 48");
    }

    pub fn write_registry(&self, descriptor_jsons: Vec<String>, executor_factory: String, api_name: String, generator_plugin_id: String, tenant_package: String, tenant_package_prefix: Option<String>, output_dir: File, schema_binary: Option<File>, schema_files: Vec<File>, schema_root: Option<File>, forbidden_selection_directives: HashSet<String>, tenant_metadata: HashMap<String, String>) {
        write_registry_from_descriptors(descriptor_jsons.map(todo!("translate CallableReferenceExpression at Kotlin line 71")), executor_factory, api_name, generator_plugin_id, tenant_package, tenant_package_prefix, output_dir, schema_binary, schema_files, schema_root, forbidden_selection_directives, tenant_metadata);
    }

    fn write_registry_from_descriptors(&self, descriptors: Vec<PerSourceDescriptorFile>, executor_factory: String, api_name: String, generator_plugin_id: String, tenant_package: String, tenant_package_prefix: Option<String>, output_dir: File, schema_binary: Option<File>, schema_files: Vec<File>, schema_root: Option<File>, forbidden_selection_directives: HashSet<String>, tenant_metadata: HashMap<String, String>) {
        ExecutionRegistryConfigFile::require_valid_api_name(api_name);
        let bootstrap_classes = descriptors.todo!("translate CallExpression at Kotlin line 102");
        if bootstrap_classes.len() > 1 {
            error("Each tenant module may declare at most one @TenantBootstrapper class, ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 105"));
        };
        let fragments_by_name: HashMap<String, String> = build_fragments_by_name(descriptors);
        validate_name_conflicts(descriptors, fragments_by_name);
        let tenant_module_name = tenant_module_name_from_package(tenant_package, tenant_package_prefix);
        todo!("translate CallExpression at Kotlin line 115");
        if schema_files.is_not_empty() {
            let sorted_files = schema_files.sorted_by(todo!("translate CallableReferenceExpression at Kotlin line 120"));
            let type_definition_registry = todo!("translate SafeQualifiedExpression at Kotlin line 121").unwrap_or_else(|| read_types_from_files(sorted_files));
            let schema = UnExecutableSchemaGenerator::make_un_executable_schema(type_definition_registry);
            let viaduct_schema = todo!("translate SafeQualifiedExpression at Kotlin line 123").unwrap_or_else(|| ViaductSchema::from_type_definition_registry(type_definition_registry));
            validate_against_schema(descriptors, fragments_by_name, schema, viaduct_schema, tenant_module_name, forbidden_selection_directives);
        };
        let output_file = output_dir.resolve(registry_resource_path(tenant_package, tenant_package_prefix, generator_plugin_id));
        output_file.parent_file.mkdirs();
        self.mapper.writer_with_default_pretty_printer().write_value(output_file, build_execution_registry(executor_factory, api_name, tenant_package, tenant_package_prefix, descriptors, fragments_by_name, bootstrap_classes.single_or_null(), tenant_metadata));
    }

    fn validate_against_schema(&self, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>, schema: GraphQLSchema, viaduct_schema: ViaductSchema, tenant_module_name: String, forbidden_selection_directives: HashSet<String>) {
        validate_assembled_named_fragments(descriptors, fragments_by_name, schema, forbidden_selection_directives);
        validate_assembled_rss(descriptors, fragments_by_name, schema, viaduct_schema, tenant_module_name, forbidden_selection_directives);
        validate_assembled_operations(descriptors, fragments_by_name, schema, forbidden_selection_directives);
    }

    fn build_fragments_by_name(&self, descriptors: Vec<PerSourceDescriptorFile>) -> HashMap<String, String> {
        let by_name = HashMap::new();
        let errors = vec![];
        descriptors.todo!("translate CallExpression at Kotlin line 168").todo!("translate CallExpression at Kotlin line 168");
        if errors.is_not_empty() {
            error("Named fragment name conflicts:\n".to_owned() + errors.join_to_string("\n".to_owned()));
        };
        return by_name;
    }

    fn validate_name_conflicts(&self, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>) {
        if fragments_by_name.is_empty() { return };
        let errors = vec![];
        descriptors.todo!("translate CallExpression at Kotlin line 191").todo!("translate CallExpression at Kotlin line 191");
        if errors.is_not_empty() {
            error("RSS fragment name conflicts with @GraphQLFragment names:\n".to_owned() + errors.join_to_string("\n".to_owned()));
        };
    }

    fn validate_assembled_named_fragments(&self, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>, schema: GraphQLSchema, forbidden_selection_directives: HashSet<String>) {
        let fragments = descriptors.todo!("translate CallExpression at Kotlin line 216");
        if fragments.is_empty() { return };
        let validator = NamedFragmentValidator::new(schema, forbidden_selection_directives);
        let errors = vec![];
        fragments.todo!("translate CallExpression at Kotlin line 221");
        if errors.is_not_empty() {
            error("@GraphQLFragment validation failed at assembly:\n".to_owned() + errors.join_to_string("\n".to_owned()));
        };
    }

    fn validate_assembled_rss(&self, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>, schema: GraphQLSchema, viaduct_schema: ViaductSchema, tenant_module_name: String, forbidden_selection_directives: HashSet<String>) {
        let rss_validator = RequiredSelectionSetValidator::new(schema, tenant_module_name, viaduct_schema, forbidden_selection_directives);
        let errors = vec![];
        descriptors.todo!("translate CallExpression at Kotlin line 248").todo!("translate CallExpression at Kotlin line 248");
        if errors.is_not_empty() {
            error("RSS validation failed at assembly:\n".to_owned() + errors.join_to_string("\n".to_owned()));
        };
    }

    fn validate_assembled_operations(&self, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>, schema: GraphQLSchema, forbidden_selection_directives: HashSet<String>) {
        let operations = descriptors.todo!("translate CallExpression at Kotlin line 273");
        if operations.is_empty() { return };
        let validator = GraphQLOperationValidator::new(schema, forbidden_selection_directives);
        let errors = vec![];
        operations.todo!("translate CallExpression at Kotlin line 278");
        if errors.is_not_empty() {
            error("@GraphQLOperation validation failed at assembly:\n".to_owned() + errors.join_to_string("\n".to_owned()));
        };
    }

    fn normalize_selections(&self, selections: String, type_name: String) -> String { if SelectionsParserUtils::is_shorthand_form(selections) {
        SelectionsParserUtils::wrap_shorthand_as_fragment(selections, type_name);
    } else {
        selections;
    } }

    fn build_execution_registry(&self, executor_factory: String, api_name: String, tenant_package: String, tenant_package_prefix: Option<String>, descriptors: Vec<PerSourceDescriptorFile>, fragments_by_name: HashMap<String, String>, bootstrap_class: Option<String>, tenant_metadata: HashMap<String, String>) -> ExecutionRegistryConfigFile {
        todo!("translate CallExpression at Kotlin line 310");
        let nodes = descriptors.todo!("translate CallExpression at Kotlin line 314").todo!("translate CallExpression at Kotlin line 314");
        let fields = descriptors.todo!("translate CallExpression at Kotlin line 328").todo!("translate CallExpression at Kotlin line 328");
        return ExecutionRegistryConfigFile::new(tenant_module_name_from_package(tenant_package, tenant_package_prefix), api_name, executor_factory, nodes, fields, bootstrap_class, fragments_by_name.values.sorted());
    }

    fn parse_fragment_name(&self, fragment_text: String) -> String { DocumentParser::parse(fragment_text)::get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 364").java)::single()::name }

    fn with_named_fragments_appended(&self, known_fragments: HashMap<String, String>, type_name: String) -> SelectionsBlock {
        if known_fragments.is_empty() { return self };
        let normalized = normalize_selections(selections, type_name);
        let doc = DocumentParser::parse(normalized);
        let existing_fragment_defs = doc.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 383").java);
        let already_defined = existing_fragment_defs.todo!("translate CallExpression at Kotlin line 384").to_set();
        let all_selection_sets: Vec<SelectionSet> = existing_fragment_defs.todo!("translate CallExpression at Kotlin line 385");
        let referenced = collect_reachable_fragment_names(all_selection_sets, known_fragments, already_defined);
        if referenced.is_empty() { return self };
        let entry_name = SelectionsParserUtils::find_entry_point_fragment(existing_fragment_defs)::name;
        let base_selections = if entry_name != SelectionsParserUtils::entry_point_fragment_name {
            normalized.replace_first(format!("fragment {} ", entry_name), todo!("translate StringTemplateExpression at Kotlin line 395"));
        } else {
            normalized;
        };
        let appended = referenced.todo!("translate CallExpression at Kotlin line 400");
        return copy(format!("{}\n{}", base_selections, appended));
    }

    fn collect_reachable_fragment_names(&self, roots: Vec<SelectionSet>, known_fragments: HashMap<String, String>, already_defined: HashSet<String>) -> Vec<String> { FragmentSpreadCollector::collect_reachable_external_fragments(roots, known_fragments, already_defined) }

    fn selection_pairs(&self) -> Vec<SelectionPair> { list_of_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 419"), todo!("translate SafeQualifiedExpression at Kotlin line 420")) }

    fn to_engine_selections_block(&self) -> SelectionsBlockConfig {
        return SelectionsBlockConfig::new(selections, variables_providers.todo!("translate CallExpression at Kotlin line 426"));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TenantModuleConfigAssembler_SelectionPair {
    pub block: SelectionsBlock,
    pub type_name: String,
    pub is_query: bool,
}

impl TenantModuleConfigAssembler_SelectionPair {
    pub fn new(block: SelectionsBlock, type_name: String, is_query: bool) -> Self {
        Self { block, type_name, is_query }
    }
}
