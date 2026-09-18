// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/ResolverParamsExtractorTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;
use vd_service_api::tenant_bootstrapper::TenantBootstrapper;

// Kotlin line 29
pub struct ResolverParamsExtractorTest {

}

impl ResolverParamsExtractorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn extract_by_file_groups_node_resolvers_by_file_and_sorts_them(&self) {
        let logger = RecordingKspLogger::new();
        let file = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned());
        let example_node_base = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 46"), todo!("translate BinaryExpression at Kotlin line 46"), todo!("translate BinaryExpression at Kotlin line 46")))], None, vec![]);
        let account_base = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.Account".to_owned(), "Account".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 60")))], None, vec![]);
        let resolver_annotation = vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 71"), todo!("translate BinaryExpression at Kotlin line 72"), todo!("translate BinaryExpression at Kotlin line 73")))];
        let example_resolver_b = ks_class_declaration("com.example.feature.resolvers.ZExampleNodeResolver".to_owned(), "ZExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), resolver_annotation, vec![example_node_base], file, vec![]);
        let example_resolver_a = ks_class_declaration("com.example.feature.resolvers.AExampleNodeResolver".to_owned(), "AExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), resolver_annotation, vec![example_node_base], file, vec![]);
        let account_resolver = ks_class_declaration("com.example.feature.resolvers.AccountResolver".to_owned(), "AccountResolver".to_owned(), "com.example.feature.resolvers".to_owned(), resolver_annotation, vec![account_base], file, vec![]);
        let resolver = ks_resolver(vec![ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![example_resolver_b, example_resolver_a, account_resolver])], vec![example_resolver_b, example_resolver_a, account_resolver]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        let descriptor = result.values.single();
        assert!(descriptor.fields.is_empty());
        assert_eq!(3, descriptor.nodes.len());
        assert_eq!("Account".to_owned(), descriptor.nodes[0].type_name);
        assert_eq!("com.example.feature.resolvers.AccountResolver".to_owned(), descriptor.nodes[0].impl_fqn);
        assert_eq!("ExampleNode".to_owned(), descriptor.nodes[1].type_name);
        assert_eq!("com.example.feature.resolvers.AExampleNodeResolver".to_owned(), descriptor.nodes[1].impl_fqn);
        assert_eq!("ExampleNode".to_owned(), descriptor.nodes[2].type_name);
        assert_eq!("com.example.feature.resolvers.ZExampleNodeResolver".to_owned(), descriptor.nodes[2].impl_fqn);
    }

    pub fn extract_by_file_extracts_field_resolvers_and_ignores_non_resolvers(&self) {
        let logger = RecordingKspLogger::new();
        let file = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned());
        let field_base = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 170"), todo!("translate BinaryExpression at Kotlin line 171"), todo!("translate BinaryExpression at Kotlin line 172"), todo!("translate BinaryExpression at Kotlin line 173")))], None, vec![]);
        let field_resolver = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], vec![field_base], file, vec![]);
        let non_resolver = ks_class_declaration("com.example.feature.resolvers.NotAResolver".to_owned(), "NotAResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], file, vec![]);
        let resolver = ks_resolver(vec![ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![field_resolver, non_resolver])], vec![field_resolver]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        let descriptor = result.values.single();
        assert!(descriptor.nodes.is_empty());
        assert_eq!(1, descriptor.fields.len());
        assert_eq!("ExampleNode".to_owned(), descriptor.fields.single().type_name);
        assert_eq!("name".to_owned(), descriptor.fields.single().field_name);
        assert_eq!("com.example.feature.resolvers.ExampleNameResolver".to_owned(), descriptor.fields.single().impl_fqn);
    }

    pub fn extract_by_file_skips_declarations_without_containing_file(&self) {
        let logger = RecordingKspLogger::new();
        let example_node_base = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 236"), todo!("translate BinaryExpression at Kotlin line 236"), todo!("translate BinaryExpression at Kotlin line 236")))], None, vec![]);
        let resolver_without_file = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 251"), todo!("translate BinaryExpression at Kotlin line 252"), todo!("translate BinaryExpression at Kotlin line 253")))], vec![example_node_base], None, vec![]);
        let resolver = ks_resolver(vec![ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![resolver_without_file])], vec![resolver_without_file]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty());
        assert!(logger.warns.todo!("translate CallExpression at Kotlin line 280"), logger.warns.join_to_string("\n".to_owned()));
    }

    pub fn extract_by_file_skips_node_resolvers_without_resolver_and_includes_those_with_it(&self) {
        let logger = RecordingKspLogger::new();
        let file = ks_file("com.example.feature.resolvers".to_owned(), "MixedResolvers.kt".to_owned());
        let node_base = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.Item".to_owned(), "Item".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 301"), todo!("translate BinaryExpression at Kotlin line 301"), todo!("translate BinaryExpression at Kotlin line 301")))], None, vec![]);
        let resolver_annotation = vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 312"), todo!("translate BinaryExpression at Kotlin line 313"), todo!("translate BinaryExpression at Kotlin line 314")))];
        let active_resolver = ks_class_declaration("com.example.feature.resolvers.ItemResolver".to_owned(), "ItemResolver".to_owned(), "com.example.feature.resolvers".to_owned(), resolver_annotation, vec![node_base], file, vec![]);
        let draft_resolver = ks_class_declaration("com.example.feature.resolvers.ItemResolverV2".to_owned(), "ItemResolverV2".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], vec![node_base], file, vec![]);
        let resolver = ks_resolver(vec![ks_file("com.example.feature.resolvers".to_owned(), "MixedResolvers.kt".to_owned(), vec![active_resolver, draft_resolver])], vec![active_resolver]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        let descriptor = result.values.single();
        assert_eq!(1, descriptor.nodes.len());
        assert_eq!("com.example.feature.resolvers.ItemResolver".to_owned(), descriptor.nodes.single().impl_fqn);
        assert!(descriptor.fields.is_empty());
    }

    pub fn extract_by_file_sets_bootstrap_class_when_a_tenant_bootstrapper_annotated_class_is_found(&self) {
        let logger = RecordingKspLogger::new();
        let bootstrapper_file = ks_file("com.example.feature".to_owned(), "FeatureTenantBootstrapper.kt".to_owned());
        let bootstrapper_class = ks_class_declaration("com.example.feature.FeatureTenantBootstrapper".to_owned(), "FeatureTenantBootstrapper".to_owned(), "com.example.feature".to_owned(), bootstrapper_file);
        let file_with_bootstrapper = ks_file("com.example.feature".to_owned(), "FeatureTenantBootstrapper.kt".to_owned(), vec![bootstrapper_class]);
        let resolver = ks_resolver(vec![file_with_bootstrapper], vec![bootstrapper_class]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        assert_eq!("com.example.feature.FeatureTenantBootstrapper".to_owned(), result.values.single().bootstrap_class);
        assert!(logger.errors.is_empty(), todo!("translate StringTemplateExpression at Kotlin line 394"));
    }

    pub fn extract_by_file_extracts_named_fragment_text(&self) {
        let logger = RecordingKspLogger::new();
        let fragment_file = ks_file("com.example.feature.fragments".to_owned(), "UserFragments.kt".to_owned());
        let fragment_declaration = ks_class_declaration("com.example.feature.fragments.UserCoreFieldsFragment".to_owned(), "UserCoreFieldsFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 412")))], fragment_file, ClassKind::object, NonExistLocation);
        let file_with_fragment = ks_file("com.example.feature.fragments".to_owned(), "UserFragments.kt".to_owned(), vec![fragment_declaration]);
        let resolver = ks_resolver(vec![file_with_fragment], vec![fragment_declaration]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        let descriptor = result.values.single();
        assert_eq!(1, descriptor.named_fragments.len());
        assert_eq!("fragment UserCoreFields on User { id name }".to_owned(), descriptor.named_fragments.single().text);
        assert!(logger.errors.is_empty(), todo!("translate StringTemplateExpression at Kotlin line 436"));
    }

    pub fn extract_by_file_captures_the_fragment_from_annotation_grt_type_name(&self) {
        let logger = RecordingKspLogger::new();
        let user_grt = ks_class_declaration("viaduct.api.grts.User".to_owned(), "User".to_owned(), "viaduct.api.grts".to_owned(), None);
        let fragment_base = ks_class_declaration(require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 450").qualified_name), "FragmentFromAnnotation".to_owned(), "viaduct.api.documents".to_owned(), None);
        let fragment_file = ks_file("com.example.feature.fragments".to_owned(), "UserFragments.kt".to_owned());
        let fragment_declaration = ks_class_declaration("com.example.feature.fragments.UserCoreFieldsFragment".to_owned(), "UserCoreFieldsFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 467")))], vec![ks_type_reference(fragment_base, vec![user_grt])], fragment_file, ClassKind::object, NonExistLocation);
        let file_with_fragment = ks_file("com.example.feature.fragments".to_owned(), "UserFragments.kt".to_owned(), vec![fragment_declaration]);
        let resolver = ks_resolver(vec![file_with_fragment], vec![fragment_declaration]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        let fragment = result.values.single().named_fragments.single();
        assert_eq!("fragment UserCoreFields on User { id name }".to_owned(), fragment.text);
        assert_eq!("User".to_owned(), fragment.grt_type_name);
        assert!(logger.errors.is_empty(), todo!("translate StringTemplateExpression at Kotlin line 491"));
    }

    pub fn extract_by_file_extracts_named_operations_with_kind_from_base_class(&self) {
        let logger = RecordingKspLogger::new();
        let query_base = ks_class_declaration(require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 499").qualified_name), "QueryFromAnnotation".to_owned(), "viaduct.api.documents".to_owned(), None);
        let mutation_base = ks_class_declaration(require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 505").qualified_name), "MutationFromAnnotation".to_owned(), "viaduct.api.documents".to_owned(), None);
        let op_file = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned());
        let query_op = ks_class_declaration("com.example.feature.ops.EchoQuery".to_owned(), "EchoQuery".to_owned(), "com.example.feature.ops".to_owned(), vec![ks_annotation("GraphQLOperation".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 517")))], vec![query_base], op_file, ClassKind::object);
        let mutation_op = ks_class_declaration("com.example.feature.ops.RecordMutation".to_owned(), "RecordMutation".to_owned(), "com.example.feature.ops".to_owned(), vec![ks_annotation("GraphQLOperation".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 528")))], vec![mutation_base], op_file, ClassKind::object);
        let file_with_ops = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned(), vec![query_op, mutation_op]);
        let resolver = ks_resolver(vec![file_with_ops], vec![query_op, mutation_op]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        let operations = result.values.single().named_operations;
        assert_eq!(2, operations.len());
        assert_eq!(OperationDescriptor::new("{ echo }".to_owned(), OperationKind::query, "com.example.feature.ops.EchoQuery".to_owned()), operations[0]);
        assert_eq!(OperationDescriptor::new("mutation { record }".to_owned(), OperationKind::mutation, "com.example.feature.ops.RecordMutation".to_owned()), operations[1]);
        assert!(logger.errors.is_empty(), todo!("translate StringTemplateExpression at Kotlin line 558"));
    }

    pub fn extract_by_file_logs_error_and_skips_graph_ql_operation_without_a_recognized_base_class(&self) {
        let logger = RecordingKspLogger::new();
        let op_file = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned());
        let bad_op = ks_class_declaration("com.example.feature.ops.OrphanQuery".to_owned(), "OrphanQuery".to_owned(), "com.example.feature.ops".to_owned(), vec![ks_annotation("GraphQLOperation".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 571")))], vec![], op_file, ClassKind::object);
        let file_with_op = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned(), vec![bad_op]);
        let resolver = ks_resolver(vec![file_with_op], vec![bad_op]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors for @GraphQLOperation without base class".to_owned());
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 589"), todo!("translate StringTemplateExpression at Kotlin line 590"));
    }

    pub fn extract_by_file_logs_error_and_skips_non_object_graph_ql_operation_declaration(&self) {
        let logger = RecordingKspLogger::new();
        let op_file = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned());
        let non_object = ks_class_declaration("com.example.feature.ops.NotAnObject".to_owned(), "NotAnObject".to_owned(), "com.example.feature.ops".to_owned(), vec![ks_annotation("GraphQLOperation".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 604")))], op_file, ClassKind::class);
        let file_with_op = ks_file("com.example.feature.ops".to_owned(), "Operations.kt".to_owned(), vec![non_object]);
        let resolver = ks_resolver(vec![file_with_op], vec![non_object]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors for non-object @GraphQLOperation".to_owned());
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 621"), todo!("translate StringTemplateExpression at Kotlin line 622"));
    }

    pub fn extract_by_file_logs_error_and_skips_non_object_graph_ql_fragment_declaration(&self) {
        let logger = RecordingKspLogger::new();
        let fragment_file = ks_file("com.example.feature.fragments".to_owned(), "BadFragment.kt".to_owned());
        let class_declaration = ks_class_declaration("com.example.feature.fragments.BadFragment".to_owned(), "BadFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 641")))], fragment_file, ClassKind::class, NonExistLocation);
        let file_with_bad_fragment = ks_file("com.example.feature.fragments".to_owned(), "BadFragment.kt".to_owned(), vec![class_declaration]);
        let resolver = ks_resolver(vec![file_with_bad_fragment], vec![class_declaration]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors for non-object @GraphQLFragment".to_owned());
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 663"), todo!("translate StringTemplateExpression at Kotlin line 664"));
    }

    pub fn extract_by_file_logs_error_and_skips_graph_ql_fragment_with_blank_value(&self) {
        let logger = RecordingKspLogger::new();
        let fragment_file = ks_file("com.example.feature.fragments".to_owned(), "BlankFragment.kt".to_owned());
        let fragment_declaration = ks_class_declaration("com.example.feature.fragments.BlankFragment".to_owned(), "BlankFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 683")))], fragment_file, ClassKind::object, NonExistLocation);
        let file_with_blank_fragment = ks_file("com.example.feature.fragments".to_owned(), "BlankFragment.kt".to_owned(), vec![fragment_declaration]);
        let resolver = ks_resolver(vec![file_with_blank_fragment], vec![fragment_declaration]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors for blank fragment text".to_owned());
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 705"), todo!("translate StringTemplateExpression at Kotlin line 706"));
    }

    pub fn extract_by_file_warns_and_skips_graph_ql_fragment_without_containing_file(&self) {
        let logger = RecordingKspLogger::new();
        let fragment_declaration = ks_class_declaration("com.example.feature.fragments.OrphanFragment".to_owned(), "OrphanFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 721")))], None, ClassKind::object, NonExistLocation);
        let resolver = ks_resolver(vec![], vec![fragment_declaration]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors when fragment has no containing file".to_owned());
        assert!(logger.warns.todo!("translate CallExpression at Kotlin line 738"), todo!("translate StringTemplateExpression at Kotlin line 739"));
    }

    pub fn extract_by_file_sorts_named_fragments_alphabetically_by_text(&self) {
        let logger = RecordingKspLogger::new();
        let fragment_file = ks_file("com.example.feature.fragments".to_owned(), "MultiFragments.kt".to_owned());
        let z_fragment = ks_class_declaration("com.example.feature.fragments.ZFragment".to_owned(), "ZFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 759")))], fragment_file, ClassKind::object, NonExistLocation);
        let a_fragment = ks_class_declaration("com.example.feature.fragments.AFragment".to_owned(), "AFragment".to_owned(), "com.example.feature.fragments".to_owned(), vec![ks_annotation("GraphQLFragment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 774")))], fragment_file, ClassKind::object, NonExistLocation);
        let file_with_fragments = ks_file("com.example.feature.fragments".to_owned(), "MultiFragments.kt".to_owned(), vec![z_fragment, a_fragment]);
        let resolver = ks_resolver(vec![file_with_fragments], vec![z_fragment, a_fragment]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert_eq!(1, result.len());
        let fragments = result.values.single().named_fragments;
        assert_eq!(2, fragments.len());
        assert_eq!("fragment AFields on AType { id }".to_owned(), fragments[0].text);
        assert_eq!("fragment ZFields on ZType { id }".to_owned(), fragments[1].text);
    }

    pub fn extract_by_file_logs_error_and_excludes_file_when_two_tenant_bootstrapper_classes_are_in_same_file(&self) {
        let logger = RecordingKspLogger::new();
        let bootstrapper_file = ks_file("com.example.feature".to_owned(), "Bootstrappers.kt".to_owned());
        let first_class = ks_class_declaration("com.example.feature.BootstrapperA".to_owned(), "BootstrapperA".to_owned(), "com.example.feature".to_owned(), bootstrapper_file);
        let second_class = ks_class_declaration("com.example.feature.BootstrapperB".to_owned(), "BootstrapperB".to_owned(), "com.example.feature".to_owned(), bootstrapper_file);
        let file_with_two = ks_file("com.example.feature".to_owned(), "Bootstrappers.kt".to_owned(), vec![first_class, second_class]);
        let resolver = ks_resolver(vec![file_with_two], vec![first_class, second_class]);
        let result = ResolverParamsExtractor::new(resolver, logger)::extract_by_file();
        assert!(result.is_empty(), "Expected no descriptors when file has two bootstrappers".to_owned());
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 837"), todo!("translate StringTemplateExpression at Kotlin line 838"));
    }
}

// Kotlin line 843
fn ks_resolver(files: Vec<KSFile>, bootstrapper_annotated: Vec<KSAnnotated>, resolver_annotated: Vec<KSAnnotated>, fragment_annotated: Vec<KSAnnotated>, operation_annotated: Vec<KSAnnotated>) -> Resolver {
    let tenant_bootstrapper_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 850").qualified_name);
    let resolver_annotation_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 851").qualified_name);
    let graphql_fragment_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 852").qualified_name);
    let graphql_operation_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 853").qualified_name);
    return todo!("translate CallExpression at Kotlin line 854");
}

// Kotlin line 871
fn ks_file(package_name: String, file_name: String, declarations: Vec<KSDeclaration>) -> KSFile {
    let package_name_value = ks_name(package_name);
    let identity = format!("{}/{}", package_name, file_name);
    let file_path = if package_name.is_blank() { file_name } else { todo!("translate StringTemplateExpression at Kotlin line 878") };
    return todo!("translate CallExpression at Kotlin line 880");
}

// Kotlin line 897
fn ks_class_declaration(qualified_name: String, simple_name: String, package_name: String, annotations: Vec<KSAnnotation>, super_declarations: Vec<KSClassDeclaration>, super_type_references: Vec<KSTypeReference>, containing_file: Option<KSFile>, declarations: Vec<KSDeclaration>, class_kind: ClassKind, location: Location) -> KSClassDeclaration {
    let qualified_name_value = ks_name(qualified_name);
    let simple_name_value = ks_name(simple_name);
    let package_name_value = ks_name(package_name);
    let super_types = super_declarations.todo!("translate CallExpression at Kotlin line 912") + super_type_references;
    return todo!("translate CallExpression at Kotlin line 914");
}

// Kotlin line 932
fn ks_annotation(simple_name: String, args: HashMap<String, Option<KotlinAny>>) -> KSAnnotation {
    let short_name = ks_name(simple_name);
    let arguments = args.todo!("translate CallExpression at Kotlin line 937");
    return todo!("translate CallExpression at Kotlin line 939");
}

// Kotlin line 949
fn ks_value_argument(name: String, value: Option<KotlinAny>) -> KSValueArgument {
    let argument_name = ks_name(name);
    return todo!("translate CallExpression at Kotlin line 955");
}

// Kotlin line 965
fn ks_type_reference(declaration: KSClassDeclaration, type_arguments: Vec<KSClassDeclaration>) -> KSTypeReference {
    let arguments = type_arguments.todo!("translate CallExpression at Kotlin line 969");
    let type_ = todo!("translate CallExpression at Kotlin line 970");
    return todo!("translate CallExpression at Kotlin line 979");
}

// Kotlin line 988
fn ks_type_argument(declaration: KSClassDeclaration) -> KSTypeArgument {
    let type_reference = ks_type_reference(declaration);
    return todo!("translate CallExpression at Kotlin line 990");
}

// Kotlin line 999
fn ks_name(value: String) -> KSName {
    return todo!("translate CallExpression at Kotlin line 1000");
}

// Kotlin line 1011
fn unsupported(name: String) -> ! {
    todo!("map exception to Result at Kotlin line 1012");
}

// Kotlin line 1015
fn proxy<T>(type_: Class<T>, handler: Box<dyn Fn(Method, Option<Vec<Option<KotlinAny>>>) -> Option<KotlinAny>>) -> T {
    return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1020");
}
