// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variable::Variable;

// Kotlin line 20
pub struct RegistryExtractorExtensionsTest {

}

impl RegistryExtractorExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_resolver_params_returns_node_params_for_node_resolver(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 32"), todo!("translate BinaryExpression at Kotlin line 32"), todo!("translate BinaryExpression at Kotlin line 32")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 47"), todo!("translate BinaryExpression at Kotlin line 48"), todo!("translate BinaryExpression at Kotlin line 49")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let node = result.should_be_instance_of();
        assert_eq!("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), node.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert_eq!(format!("com.example.feature.resolverbases.NodeResolvers\{}", example_node), node.resolver_base_class);
        assert_eq!("ExampleNodeResolver".to_owned(), node.attribution);
        assert_eq!(false, node.is_batching);
        assert_eq!(false, node.is_selective);
        assert!(logger.warns.is_empty(), logger.warns.join_to_string("\n".to_owned()));
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_node_params_through_an_intermediate_class(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 80"), todo!("translate BinaryExpression at Kotlin line 80"), todo!("translate BinaryExpression at Kotlin line 80")))]);
        let intermediate_declaration = ks_class_declaration("com.example.feature.resolvers.SharedNodeResolver".to_owned(), "SharedNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![intermediate_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 99"), todo!("translate BinaryExpression at Kotlin line 100"), todo!("translate BinaryExpression at Kotlin line 101")))]);
        let node = resolver_declaration.to_resolver_params(logger).should_be_instance_of();
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert_eq!(format!("com.example.feature.resolverbases.NodeResolvers\{}", example_node), node.resolver_base_class);
        assert_eq!(true, node.is_batching);
        assert_eq!(true, node.is_selective);
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_field_params_for_field_resolver(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 128"), todo!("translate BinaryExpression at Kotlin line 129"), todo!("translate BinaryExpression at Kotlin line 130"), todo!("translate BinaryExpression at Kotlin line 131")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let field = result.should_be_instance_of();
        assert_eq!("com.example.feature.resolvers.ExampleNameResolver".to_owned(), field.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), field.type_name);
        assert_eq!("name".to_owned(), field.field_name);
        assert_eq!("com.example.feature.resolverbases.ExampleName".to_owned(), field.resolver_base_class);
        assert_eq!("ExampleNameResolver".to_owned(), field.attribution);
        assert_eq!(false, field.is_batching);
        assert_eq!(false, field.is_selective);
        assert_null(field.object_selections);
        assert_null(field.query_selections);
        assert!(logger.warns.is_empty(), logger.warns.join_to_string("\n".to_owned()));
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_field_params_through_an_intermediate_class(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 174"), todo!("translate BinaryExpression at Kotlin line 175"), todo!("translate BinaryExpression at Kotlin line 176"), todo!("translate BinaryExpression at Kotlin line 177")))]);
        let intermediate_declaration = ks_class_declaration("com.example.feature.resolvers.SharedNameResolver".to_owned(), "SharedNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![intermediate_declaration]);
        let field = resolver_declaration.to_resolver_params(logger).should_be_instance_of();
        assert_eq!("ExampleNode".to_owned(), field.type_name);
        assert_eq!("name".to_owned(), field.field_name);
        assert_eq!("com.example.feature.resolverbases.ExampleName".to_owned(), field.resolver_base_class);
        assert_eq!(true, field.is_batching);
        assert_eq!(true, field.is_selective);
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_counts_the_same_annotated_base_reached_through_two_paths_once(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 217"), todo!("translate BinaryExpression at Kotlin line 218"), todo!("translate BinaryExpression at Kotlin line 219"), todo!("translate BinaryExpression at Kotlin line 220")))]);
        let left_intermediate = ks_class_declaration("com.example.feature.resolvers.LeftIntermediate".to_owned(), "LeftIntermediate".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration]);
        let right_intermediate = ks_class_declaration("com.example.feature.resolvers.RightIntermediate".to_owned(), "RightIntermediate".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![left_intermediate, right_intermediate]);
        let field = resolver_declaration.to_resolver_params(logger).should_be_instance_of();
        assert_eq!("com.example.feature.resolverbases.ExampleName".to_owned(), field.resolver_base_class);
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_field_params_with_fragments_when_resolver_annotation_is_present(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 262"), todo!("translate BinaryExpression at Kotlin line 263"), todo!("translate BinaryExpression at Kotlin line 264"), todo!("translate BinaryExpression at Kotlin line 265")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 281"), todo!("translate BinaryExpression at Kotlin line 282"), todo!("translate BinaryExpression at Kotlin line 283")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let field = result.should_be_instance_of();
        assert_eq!("fragment _ on ExampleNode { firstName lastName }".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 293"));
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 294").is_null_or_empty());
        assert_null(field.query_selections);
    }

    pub fn to_resolver_params_errors_when_no_annotated_resolver_base_ancestor_exists(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.other.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.other".to_owned(), vec![], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 322"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_multiple_annotated_resolver_base_ancestors_exist(&self) {
        let logger = RecordingKspLogger::new();
        let first_base = ks_class_declaration("com.example.feature.resolverbases.First".to_owned(), "First".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 342"), todo!("translate BinaryExpression at Kotlin line 343"), todo!("translate BinaryExpression at Kotlin line 344"), todo!("translate BinaryExpression at Kotlin line 345")))]);
        let second_base = ks_class_declaration("com.example.feature.resolverbases.Second".to_owned(), "Second".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 358"), todo!("translate BinaryExpression at Kotlin line 359"), todo!("translate BinaryExpression at Kotlin line 360"), todo!("translate BinaryExpression at Kotlin line 361")))]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.AmbiguousResolver".to_owned(), "AmbiguousResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![first_base, second_base]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 377"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_null_and_logs_error_for_local_class(&self) {
        let logger = RecordingKspLogger::new();
        let local_parent = ks_non_class_declaration("someFunction".to_owned());
        let local_declaration = ks_local_class_declaration("LocalResolver".to_owned(), local_parent);
        let result = local_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 401"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_null_and_logs_error_when_qualified_name_is_null(&self) {
        let logger = RecordingKspLogger::new();
        let resolver_declaration = ks_class_declaration_with_null_qualified_name("AnonymousResolver".to_owned());
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 418"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_supertype_declaration_is_not_a_class(&self) {
        let logger = RecordingKspLogger::new();
        let non_class_declaration = ks_non_class_declaration("SomeTypeAlias".to_owned());
        let resolver_declaration = ks_class_declaration_with_non_class_supertype("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), non_class_declaration);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 441"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_class_has_no_supertypes(&self) {
        let logger = RecordingKspLogger::new();
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 462"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_null_and_logs_warn_when_is_batching_is_missing_from_node_resolver_for(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 478"), todo!("translate BinaryExpression at Kotlin line 478")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 493"), todo!("translate BinaryExpression at Kotlin line 494"), todo!("translate BinaryExpression at Kotlin line 495")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.warns.todo!("translate CallExpression at Kotlin line 506"), logger.warns.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_null_and_logs_warn_when_is_selective_is_missing_from_node_resolver_for(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 522"), todo!("translate BinaryExpression at Kotlin line 522")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 537"), todo!("translate BinaryExpression at Kotlin line 538"), todo!("translate BinaryExpression at Kotlin line 539")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.warns.todo!("translate CallExpression at Kotlin line 550"), logger.warns.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_returns_null_and_logs_warn_when_base_class_has_no_qualified_name(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_node_base_declaration_with_null_qualified_name("ExampleNode".to_owned(), "ExampleNode".to_owned());
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.warns.todo!("translate CallExpression at Kotlin line 576"), logger.warns.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_populates_provided_variables_from_variables_nested_class(&self) {
        let logger = RecordingKspLogger::new();
        let variables_annotation = ks_annotation("Variables".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 587")));
        let nested_vars_class = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver.Vars".to_owned(), "Vars".to_owned(), "com.example.feature.resolvers".to_owned(), vec![variables_annotation]);
        let variable_annotation = ks_annotation("Variable".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 598"), todo!("translate BinaryExpression at Kotlin line 598"), todo!("translate BinaryExpression at Kotlin line 598"), todo!("translate BinaryExpression at Kotlin line 598")));
        let resolver_annotation = ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 603"), todo!("translate BinaryExpression at Kotlin line 604"), todo!("translate BinaryExpression at Kotlin line 605")));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 616"), todo!("translate BinaryExpression at Kotlin line 616"), todo!("translate BinaryExpression at Kotlin line 616"), todo!("translate BinaryExpression at Kotlin line 616")))]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![resolver_annotation], vec![base_declaration], vec![nested_vars_class]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 630");
        let provider = todo!("translate SafeQualifiedExpression at Kotlin line 631");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 633")), todo!("translate SafeQualifiedExpression at Kotlin line 633"));
    }

    pub fn to_resolver_params_provided_variables_uses_empty_string_type_sentinel_when_no_variables_nested_class_present(&self) {
        let logger = RecordingKspLogger::new();
        let variable_annotation = ks_annotation("Variable".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 642"), todo!("translate BinaryExpression at Kotlin line 642"), todo!("translate BinaryExpression at Kotlin line 642"), todo!("translate BinaryExpression at Kotlin line 642")));
        let resolver_annotation = ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 647"), todo!("translate BinaryExpression at Kotlin line 648"), todo!("translate BinaryExpression at Kotlin line 649")));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 660"), todo!("translate BinaryExpression at Kotlin line 660"), todo!("translate BinaryExpression at Kotlin line 660"), todo!("translate BinaryExpression at Kotlin line 660")))]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![resolver_annotation], vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 674");
        let provider = todo!("translate SafeQualifiedExpression at Kotlin line 675");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 678")), todo!("translate SafeQualifiedExpression at Kotlin line 678"));
    }

    pub fn to_resolver_params_provided_variables_only_includes_entries_matching_the_variable_name(&self) {
        let logger = RecordingKspLogger::new();
        let variables_annotation = ks_annotation("Variables".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 688")));
        let nested_vars_class = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver.Vars".to_owned(), "Vars".to_owned(), "com.example.feature.resolvers".to_owned(), vec![variables_annotation]);
        let variable_annotation = ks_annotation("Variable".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 699"), todo!("translate BinaryExpression at Kotlin line 699"), todo!("translate BinaryExpression at Kotlin line 699"), todo!("translate BinaryExpression at Kotlin line 699")));
        let resolver_annotation = ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 704"), todo!("translate BinaryExpression at Kotlin line 705"), todo!("translate BinaryExpression at Kotlin line 706")));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 717"), todo!("translate BinaryExpression at Kotlin line 717"), todo!("translate BinaryExpression at Kotlin line 717"), todo!("translate BinaryExpression at Kotlin line 717")))]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![resolver_annotation], vec![base_declaration], vec![nested_vars_class]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 731");
        let provider = todo!("translate SafeQualifiedExpression at Kotlin line 732");
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 735")), todo!("translate SafeQualifiedExpression at Kotlin line 735"));
    }

    pub fn to_resolver_params_skips_node_resolver_without_resolver_annotation(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 749"), todo!("translate BinaryExpression at Kotlin line 749"), todo!("translate BinaryExpression at Kotlin line 749")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.loggings.todo!("translate CallExpression at Kotlin line 767"), logger.loggings.join_to_string("\n".to_owned()));
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_node_resolver_resolver_has_object_value_fragment(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 784"), todo!("translate BinaryExpression at Kotlin line 784"), todo!("translate BinaryExpression at Kotlin line 784")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 799"), todo!("translate BinaryExpression at Kotlin line 800"), todo!("translate BinaryExpression at Kotlin line 801")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 812"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_node_resolver_resolver_has_query_value_fragment(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 828"), todo!("translate BinaryExpression at Kotlin line 828"), todo!("translate BinaryExpression at Kotlin line 828")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 843"), todo!("translate BinaryExpression at Kotlin line 844"), todo!("translate BinaryExpression at Kotlin line 845")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 856"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_errors_when_node_resolver_resolver_has_variables(&self) {
        let logger = RecordingKspLogger::new();
        let variable_annotation = ks_annotation("Variable".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 868"), todo!("translate BinaryExpression at Kotlin line 869"), todo!("translate BinaryExpression at Kotlin line 870"), todo!("translate BinaryExpression at Kotlin line 871")));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 882"), todo!("translate BinaryExpression at Kotlin line 882"), todo!("translate BinaryExpression at Kotlin line 882")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 897"), todo!("translate BinaryExpression at Kotlin line 898"), todo!("translate BinaryExpression at Kotlin line 899")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        assert_null(result);
        assert!(logger.errors.todo!("translate CallExpression at Kotlin line 910"), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_succeeds_for_node_resolver_with_resolver_that_has_blank_fragments(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 926"), todo!("translate BinaryExpression at Kotlin line 926"), todo!("translate BinaryExpression at Kotlin line 926")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 941"), todo!("translate BinaryExpression at Kotlin line 942"), todo!("translate BinaryExpression at Kotlin line 943")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let node = result.should_be_instance_of();
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_succeeds_for_node_resolver_with_resolver_with_no_explicit_args(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 968"), todo!("translate BinaryExpression at Kotlin line 968"), todo!("translate BinaryExpression at Kotlin line 968")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), HashMap::new())], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let node = result.should_be_instance_of();
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn to_resolver_params_has_arguments_is_false_when_context_supertype_includes_no_arguments(&self) {
        let logger = RecordingKspLogger::new();
        let no_arguments_declaration = ks_class_declaration("viaduct.api.types.Arguments.NoArguments".to_owned(), "NoArguments".to_owned(), "viaduct.api.types".to_owned(), vec![]);
        let context_supertype = ks_class_declaration("com.example.ContextBase".to_owned(), "ContextBase".to_owned(), "com.example".to_owned(), vec![]);
        let context_type_arg = ks_type_argument(ks_type_reference(no_arguments_declaration));
        let context_class = ks_class_declaration("com.example.feature.resolverbases.ExampleName.Context".to_owned(), "Context".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![], vec![], ks_type_reference_with_args(context_supertype, vec![context_type_arg]));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1028"), todo!("translate BinaryExpression at Kotlin line 1028"), todo!("translate BinaryExpression at Kotlin line 1028"), todo!("translate BinaryExpression at Kotlin line 1028")))], vec![context_class]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1042");
        assert_eq!(false, todo!("translate SafeQualifiedExpression at Kotlin line 1044"));
    }

    pub fn to_resolver_params_has_arguments_is_true_when_context_supertype_has_no_no_arguments_type_arg(&self) {
        let logger = RecordingKspLogger::new();
        let some_arguments_declaration = ks_class_declaration("com.example.SomeArguments".to_owned(), "SomeArguments".to_owned(), "com.example".to_owned(), vec![]);
        let context_supertype = ks_class_declaration("com.example.ContextBase".to_owned(), "ContextBase".to_owned(), "com.example".to_owned(), vec![]);
        let context_type_arg = ks_type_argument(ks_type_reference(some_arguments_declaration));
        let context_class = ks_class_declaration("com.example.feature.resolverbases.ExampleName.Context".to_owned(), "Context".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![], vec![], ks_type_reference_with_args(context_supertype, vec![context_type_arg]));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1080"), todo!("translate BinaryExpression at Kotlin line 1080"), todo!("translate BinaryExpression at Kotlin line 1080"), todo!("translate BinaryExpression at Kotlin line 1080")))], vec![context_class]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1094");
        assert_eq!(true, todo!("translate SafeQualifiedExpression at Kotlin line 1096"));
    }

    pub fn to_resolver_params_query_type_name_defaults_to_query_when_no_context_class_present(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1110"), todo!("translate BinaryExpression at Kotlin line 1110"), todo!("translate BinaryExpression at Kotlin line 1110"), todo!("translate BinaryExpression at Kotlin line 1110")))], vec![]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1124");
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 1126"));
    }

    pub fn to_resolver_params_query_type_name_is_extracted_from_context_supertype_type_arg_that_implements_query(&self) {
        let logger = RecordingKspLogger::new();
        let query_interface_declaration = ks_class_declaration("viaduct.api.types.Query".to_owned(), "Query".to_owned(), "viaduct.api.types".to_owned(), vec![]);
        let query_type_declaration = ks_class_declaration("com.example.grts.SomeQuery".to_owned(), "SomeQuery".to_owned(), "com.example.grts".to_owned(), vec![query_interface_declaration], vec![]);
        let context_supertype = ks_class_declaration("com.example.ContextBase".to_owned(), "ContextBase".to_owned(), "com.example".to_owned(), vec![]);
        let context_type_arg = ks_type_argument(ks_type_reference(query_type_declaration));
        let context_class = ks_class_declaration("com.example.feature.resolverbases.ExampleName.Context".to_owned(), "Context".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![], vec![], ks_type_reference_with_args(context_supertype, vec![context_type_arg]));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1169"), todo!("translate BinaryExpression at Kotlin line 1169"), todo!("translate BinaryExpression at Kotlin line 1169"), todo!("translate BinaryExpression at Kotlin line 1169")))], vec![context_class]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1183");
        assert_eq!("SomeQuery".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 1185"));
    }

    pub fn to_resolver_params_query_type_name_defaults_to_query_when_context_has_no_type_arg_implementing_query(&self) {
        let logger = RecordingKspLogger::new();
        let no_arguments_declaration = ks_class_declaration("viaduct.api.types.Arguments.NoArguments".to_owned(), "NoArguments".to_owned(), "viaduct.api.types".to_owned(), vec![]);
        let context_supertype = ks_class_declaration("com.example.ContextBase".to_owned(), "ContextBase".to_owned(), "com.example".to_owned(), vec![]);
        let context_type_arg = ks_type_argument(ks_type_reference(no_arguments_declaration));
        let context_class = ks_class_declaration("com.example.feature.resolverbases.ExampleName.Context".to_owned(), "Context".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![], vec![], ks_type_reference_with_args(context_supertype, vec![context_type_arg]));
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1221"), todo!("translate BinaryExpression at Kotlin line 1221"), todo!("translate BinaryExpression at Kotlin line 1221"), todo!("translate BinaryExpression at Kotlin line 1221")))], vec![context_class]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1235");
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 1237"));
    }

    pub fn to_resolver_params_return_type_name_is_extracted_from_resolver_base_type_argument(&self) {
        let logger = RecordingKspLogger::new();
        let return_type_declaration = ks_class_declaration("com.example.grts.ExampleNode".to_owned(), "ExampleNode".to_owned(), "com.example.grts".to_owned(), vec![]);
        let resolver_base_declaration = ks_class_declaration("viaduct.api.ResolverBase".to_owned(), "ResolverBase".to_owned(), "viaduct.api".to_owned(), vec![]);
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1263"), todo!("translate BinaryExpression at Kotlin line 1263"), todo!("translate BinaryExpression at Kotlin line 1263"), todo!("translate BinaryExpression at Kotlin line 1263")))], vec![], vec![ks_type_reference_with_args(resolver_base_declaration, vec![ks_type_argument(ks_type_reference(return_type_declaration))])]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1280");
        assert_eq!("ExampleNode".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 1282"));
    }

    pub fn to_resolver_params_uses_dollar_separator_for_nested_base_class_in_default_package(&self) {
        let logger = RecordingKspLogger::new();
        let base_declaration = ks_class_declaration("NodeResolvers.ExampleNode".to_owned(), "ExampleNode".to_owned(), "".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1296"), todo!("translate BinaryExpression at Kotlin line 1296"), todo!("translate BinaryExpression at Kotlin line 1296")))], vec![]);
        let resolver_declaration = ks_class_declaration("ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "".to_owned(), vec![base_declaration], vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1311"), todo!("translate BinaryExpression at Kotlin line 1312"), todo!("translate BinaryExpression at Kotlin line 1313")))], vec![]);
        let result = resolver_declaration.to_resolver_params(logger);
        let node = result.should_be_instance_of();
        assert_eq!("ExampleNodeResolver".to_owned(), node.impl_fqn);
        assert_eq!(format!("NodeResolvers\{}", example_node), node.resolver_base_class);
        assert!(logger.warns.is_empty(), logger.warns.join_to_string("\n".to_owned()));
        assert!(logger.errors.is_empty(), logger.errors.join_to_string("\n".to_owned()));
    }

    pub fn extract_grt_package_prefix_finds_prefix_through_an_intermediate_class_for_a_deeply_nested_resolver(&self) {
        let grt_class = ks_class_declaration("viaduct.api.grts.SomeGrtClass".to_owned(), "SomeGrtClass".to_owned(), "viaduct.api.grts".to_owned(), vec![]);
        let context_supertype = ks_class_declaration("com.example.feature.resolverbases.FieldContext".to_owned(), "FieldContext".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![]);
        let context_class = ks_class_declaration("com.example.feature.resolverbases.ExampleName.Context".to_owned(), "Context".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![], ks_type_reference_with_args(context_supertype, vec![ks_type_argument(ks_type_reference(grt_class))]));
        let resolver_base = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1357"), todo!("translate BinaryExpression at Kotlin line 1357"), todo!("translate BinaryExpression at Kotlin line 1357"), todo!("translate BinaryExpression at Kotlin line 1357")))], vec![context_class]);
        let shared_resolver = ks_class_declaration("com.example.feature.resolvers.SharedResolver".to_owned(), "SharedResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![resolver_base]);
        let deep_resolver = ks_class_declaration("com.example.feature.resolvers.outer.Middle.DeepResolver".to_owned(), "DeepResolver".to_owned(), "com.example.feature.resolvers.outer".to_owned(), vec![shared_resolver], vec![]);
        let middle_class = ks_class_declaration("com.example.feature.resolvers.outer.Middle".to_owned(), "Middle".to_owned(), "com.example.feature.resolvers.outer".to_owned(), vec![deep_resolver]);
        let outer_class = ks_class_declaration("com.example.feature.resolvers.Outer".to_owned(), "Outer".to_owned(), "com.example.feature.resolvers".to_owned(), vec![middle_class]);
        assert_eq!("viaduct.api.grts".to_owned(), extract_grt_package_prefix(vec![outer_class]));
    }

    pub fn to_resolver_params_return_type_name_is_null_when_resolver_base_has_no_type_argument(&self) {
        let logger = RecordingKspLogger::new();
        let resolver_base_declaration = ks_class_declaration("viaduct.api.ResolverBase".to_owned(), "ResolverBase".to_owned(), "viaduct.api".to_owned(), vec![]);
        let base_declaration = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1409"), todo!("translate BinaryExpression at Kotlin line 1409"), todo!("translate BinaryExpression at Kotlin line 1409"), todo!("translate BinaryExpression at Kotlin line 1409")))], vec![], vec![ks_type_reference_with_args(resolver_base_declaration, vec![])]);
        let resolver_declaration = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![base_declaration], vec![]);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1426");
        assert_null(todo!("translate SafeQualifiedExpression at Kotlin line 1428"));
    }
}

// Kotlin line 1432
fn ks_class_declaration(qualified_name: String, simple_name: String, package_name: String, annotations: Vec<KSAnnotation>, super_declarations: Vec<KSClassDeclaration>, declarations: Vec<KSDeclaration>, context_super_type_ref: Option<KSTypeReference>, super_type_refs: Option<Vec<KSTypeReference>>) -> KSClassDeclaration {
    let qualified_name_value = ks_name(qualified_name);
    let simple_name_value = ks_name(simple_name);
    let package_name_value = ks_name(package_name);
    let super_types = super_type_refs.unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 1446")).unwrap_or_else(|| super_declarations.todo!("translate CallExpression at Kotlin line 1447"));
    return todo!("translate CallExpression at Kotlin line 1449");
}

// Kotlin line 1465
fn ks_annotation(simple_name: String, args: HashMap<String, Option<KotlinAny>>) -> KSAnnotation {
    let short_name = ks_name(simple_name);
    let arguments = args.todo!("translate CallExpression at Kotlin line 1470");
    return todo!("translate CallExpression at Kotlin line 1472");
}

// Kotlin line 1482
fn ks_value_argument(name: String, value: Option<KotlinAny>) -> KSValueArgument {
    let argument_name = ks_name(name);
    return todo!("translate CallExpression at Kotlin line 1488");
}

// Kotlin line 1498
fn ks_type_reference(declaration: KSClassDeclaration) -> KSTypeReference {
    let type_ = todo!("translate CallExpression at Kotlin line 1499");
    return todo!("translate CallExpression at Kotlin line 1507");
}

// Kotlin line 1516
fn ks_type_argument(type_ref: KSTypeReference) -> KSTypeArgument {
    return todo!("translate CallExpression at Kotlin line 1517");
}

// Kotlin line 1526
fn ks_type_reference_with_args(declaration: KSClassDeclaration, type_args: Vec<KSTypeArgument>) -> KSTypeReference {
    let type_ = todo!("translate CallExpression at Kotlin line 1530");
    return todo!("translate CallExpression at Kotlin line 1539");
}

// Kotlin line 1548
fn ks_name(value: String) -> KSName {
    return todo!("translate CallExpression at Kotlin line 1549");
}

// Kotlin line 1560
fn ks_local_class_declaration(simple_name: String, parent_declaration: KSDeclaration) -> KSClassDeclaration {
    let simple_name_value = ks_name(simple_name);
    return todo!("translate CallExpression at Kotlin line 1567");
}

// Kotlin line 1577
fn ks_class_declaration_with_null_qualified_name(simple_name: String) -> KSClassDeclaration {
    let simple_name_value = ks_name(simple_name);
    return todo!("translate CallExpression at Kotlin line 1581");
}

// Kotlin line 1592
fn ks_non_class_declaration(simple_name: String) -> KSDeclaration {
    let simple_name_value = ks_name(simple_name);
    return todo!("translate CallExpression at Kotlin line 1596");
}

// Kotlin line 1606
fn ks_class_declaration_with_non_class_supertype(qualified_name: String, simple_name: String, package_name: String, supertype_declaration: KSDeclaration) -> KSClassDeclaration {
    let qualified_name_value = ks_name(qualified_name);
    let simple_name_value = ks_name(simple_name);
    let package_name_value = ks_name(package_name);
    let type_ = todo!("translate CallExpression at Kotlin line 1617");
    let type_ref = todo!("translate CallExpression at Kotlin line 1624");
    return todo!("translate CallExpression at Kotlin line 1632");
}

// Kotlin line 1648
fn ks_node_base_declaration_with_null_qualified_name(simple_name: String, type_name: String) -> KSClassDeclaration {
    let simple_name_value = ks_name(simple_name);
    let annotation = ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1656"), todo!("translate BinaryExpression at Kotlin line 1656"), todo!("translate BinaryExpression at Kotlin line 1656")));
    return todo!("translate CallExpression at Kotlin line 1659");
}

// Kotlin line 1672
fn unsupported(name: String) -> ! {
    todo!("map exception to Result at Kotlin line 1673");
}

// Kotlin line 1676
fn proxy<T>(type_: Class<T>, handler: Box<dyn Fn(Method, Option<Vec<Option<KotlinAny>>>) -> Option<KotlinAny>>) -> T {
    todo!("translate AnnotatedExpression at Kotlin line 1680");
}
