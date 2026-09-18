// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/ResolverParamsExtractor.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_service_api::tenant_bootstrapper::TenantBootstrapper;

// Kotlin line 17
pub fn resolver_annotation() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 17").qualified_name) }

// Kotlin line 18
pub fn fragment_from_annotation_fqn() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 18").qualified_name) }

// Kotlin line 20
pub fn not_composite_fqn() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 22").qualified_name) }

// Kotlin line 24
pub struct ResolverParamsExtractor {
    resolver: Resolver,
    logger: KSPLogger,
}

impl ResolverParamsExtractor {
    pub fn new(resolver: Resolver, logger: KSPLogger) -> Self {
        Self { resolver, logger }
    }

    pub fn extract_by_file(&self) -> HashMap<KSFile, PerSourceDescriptorFile> {
        let grouped_nodes_by_file = HashMap::new();
        let grouped_fields_by_file = HashMap::new();
        let grouped_fragments_by_file = HashMap::new();
        let grouped_operations_by_file = HashMap::new();
        self.resolver.get_symbols_with_annotation(RESOLVER_ANNOTATION).filter_is_instance().todo!("translate CallExpression at Kotlin line 46");
        let graphql_fragment_annotation = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 54").qualified_name);
        self.resolver.get_symbols_with_annotation(graphql_fragment_annotation).filter_is_instance().todo!("translate CallExpression at Kotlin line 58");
        let graphql_operation_annotation = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 62").qualified_name);
        self.resolver.get_symbols_with_annotation(graphql_operation_annotation).filter_is_instance().todo!("translate CallExpression at Kotlin line 66");
        let bootstrap_class_by_file = extract_bootstrap_class_by_file();
        let all_files = (grouped_nodes_by_file.keys + grouped_fields_by_file.keys + bootstrap_class_by_file.keys + grouped_fragments_by_file.keys + grouped_operations_by_file.keys).to_sorted_set(todo!("translate CallExpression at Kotlin line 76"));
        let descriptors_by_file = all_files.todo!("translate CallExpression at Kotlin line 78").to_sorted_map(todo!("translate CallExpression at Kotlin line 92"));
        self.logger.logging_registry_extractor("Descriptor files extracted: {}".to_owned(), descriptors_by_file.len());
        return descriptors_by_file;
    }

    fn extract_bootstrap_class_by_file(&self) -> HashMap<KSFile, String> {
        let annotation_name = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 103").qualified_name);
        return self.resolver.get_symbols_with_annotation(annotation_name).filter_is_instance().todo!("translate CallExpression at Kotlin line 107").group_by(todo!("translate LambdaExpression at Kotlin line 118"), todo!("translate LambdaExpression at Kotlin line 118")).entries.todo!("translate CallExpression at Kotlin line 120").to_map();
    }

    fn collect_resolver_params(&self, declaration: KSClassDeclaration, grouped_nodes_by_file: HashMap<KSFile, Vec<Node>>, grouped_fields_by_file: HashMap<KSFile, Vec<Field>>) {
        let containing_file = declaration.containing_file.unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 141"));
        todo!("translate WhenExpression at Kotlin line 149");
    }

    fn collect_named_fragment(&self, declaration: KSClassDeclaration, grouped_fragments_by_file: HashMap<KSFile, Vec<NamedFragmentDescriptor>>) {
        if declaration.class_kind != ClassKind::object {
            self.logger.error_registry_extractor("@GraphQLFragment must be applied to a Kotlin object declaration, but {} is not an object.".to_owned(), declaration.simple_name.as_string());
            return;
        };
        let containing_file = declaration.containing_file.unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 168"));
        let fragment_text = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 176");
        if fragment_text.is_null_or_blank() {
            self.logger.error_registry_extractor("@GraphQLFragment value must not be blank on {}".to_owned(), declaration.simple_name.as_string());
            return;
        };
        grouped_fragments_by_file.todo!("translate CallExpression at Kotlin line 192").add(NamedFragmentDescriptor::new(fragment_text.trim(), declaration.fragment_grt_type_name()));
    }

    fn fragment_grt_type_name(&self) -> Option<String> {
        let fragment_from_annotation = super_types.todo!("translate CallExpression at Kotlin line 204").todo!("translate CallExpression at Kotlin line 205").unwrap_or_else(|| return None);
        let grt_declaration = todo!("translate SafeQualifiedExpression at Kotlin line 208").unwrap_or_else(|| return None);
        if todo!("translate SafeQualifiedExpression at Kotlin line 209") == NOT_COMPOSITE_FQN { return None };
        return grt_declaration.simple_name.as_string();
    }

    fn collect_named_operation(&self, declaration: KSClassDeclaration, grouped_operations_by_file: HashMap<KSFile, Vec<OperationDescriptor>>) {
        if declaration.class_kind != ClassKind::object {
            self.logger.error_registry_extractor("@GraphQLOperation must be applied to a Kotlin object declaration, but {} is not an object.".to_owned(), declaration.simple_name.as_string());
            return;
        };
        let containing_file = declaration.containing_file.unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 225"));
        let kind = declaration.operation_kind().unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 233"));
        let operation_text = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 241");
        if operation_text.is_null_or_blank() {
            self.logger.error_registry_extractor("@GraphQLOperation value must not be blank on {}".to_owned(), declaration.simple_name.as_string());
            return;
        };
        grouped_operations_by_file.todo!("translate CallExpression at Kotlin line 257").add(OperationDescriptor::new(operation_text.trim(), kind, todo!("translate SafeQualifiedExpression at Kotlin line 261").unwrap_or_else(|| declaration.simple_name.as_string())));
    }

    fn operation_kind(&self) -> Option<OperationKind> {
        let base_names = super_types.todo!("translate CallExpression at Kotlin line 269").to_set();
        return todo!("translate WhenExpression at Kotlin line 271");
    }
}
