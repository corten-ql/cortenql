// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::node_resolver_for::NodeResolverFor;
use vd_tenant_api::resolver_for::ResolverFor;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variable::Variable;

// Kotlin line 12
pub fn node_resolver_for_annotation_name() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 12").simple_name) }

// Kotlin line 13
pub fn resolver_for_annotation_name() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 13").simple_name) }

// Kotlin line 14
pub fn resolver_annotation_name() -> Inferred { require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 14").simple_name) }

// Kotlin line 15
pub fn variable_unset_value() -> Inferred { Variable::unset_string_value }

// Kotlin line 17
pub fn resolver_base_simple_names() -> Inferred { set_of("ResolverBase".to_owned(), "FieldResolverBase".to_owned(), "ConnectionResolverBase".to_owned(), "MutationResolverBase".to_owned()) }

// Kotlin line 28
pub fn to_resolver_params(receiver: KSClassDeclaration, logger: KSPLogger) -> Option<ResolverParams> {
    let impl_fqn = qualified_resolver_name(logger).unwrap_or_else(|| return None);
    let base_declaration = resolver_base_declaration(impl_fqn, logger).unwrap_or_else(|| return None);
    if base_declaration.qualified_name == None {
        logger.warn_registry_extractor("Skipping {} because base class has no qualified name".to_owned(), impl_fqn);
        return None;
    };
    let resolver_base_class = base_declaration.jvm_binary_name();
    let node_resolver_annotation = base_declaration.first_annotation_named(node_resolver_for_annotation_name);
    if node_resolver_annotation != None {
        let resolver_annotation = first_annotation_named(resolver_annotation_name);
        if resolver_annotation == None {
            logger.logging_registry_extractor("Skipping {} because it extends a @{} base but is not annotated with @{}".to_owned(), impl_fqn, node_resolver_for_annotation_name, resolver_annotation_name);
            return None;
        };
        let object_fragment = todo!("translate SafeQualifiedExpression at Kotlin line 63");
        let query_fragment = todo!("translate SafeQualifiedExpression at Kotlin line 64");
        let variables = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 65");
        if object_fragment != None || query_fragment != None || !variables.is_null_or_empty() {
            logger.error_registry_extractor("@Resolver on node resolver {} must not specify objectValueFragment, ".to_owned() + "queryValueFragment, or variables. Node resolvers do not support required selection sets.".to_owned(), impl_fqn);
            return None;
        };
        return to_node_resolver_params(impl_fqn, node_resolver_annotation, resolver_base_class, logger);
    };
    let resolver_for_annotation = base_declaration.first_annotation_named(resolver_for_annotation_name);
    if resolver_for_annotation != None {
        return to_field_resolver_params(impl_fqn, resolver_for_annotation, resolver_base_class, base_declaration, logger);
    };
    return None;
}

// Kotlin line 99
fn resolver_base_declaration(receiver: KSClassDeclaration, impl_fqn: String, logger: KSPLogger) -> Option<KSClassDeclaration> {
    let annotated_bases = annotated_resolver_base_declarations();
    if annotated_bases.len() == 1 {
        return annotated_bases.single();
    };
    let annotation_names = format!("@{} or @{}", node_resolver_for_annotation_name, resolver_for_annotation_name);
    if annotated_bases.is_empty() {
        logger.error_registry_extractor(format!("@{} class {} must inherit from exactly one resolver base annotated ", resolver_annotation_name) + "with {}, but none were found.".to_owned(), impl_fqn, annotation_names);
    } else {
        let base_names = annotated_bases.todo!("translate CallExpression at Kotlin line 118").sorted();
        logger.error_registry_extractor(format!("@{} class {} must inherit from exactly one resolver base annotated ", resolver_annotation_name) + "with {}, but found {}: {}".to_owned(), impl_fqn, annotation_names, annotated_bases.len(), base_names);
    };
    return None;
}

// Kotlin line 132
fn annotated_resolver_base_declarations(receiver: KSClassDeclaration) -> Vec<KSClassDeclaration> {
    let pending = ArrayDeque::new();
    super_types.todo!("translate CallExpression at Kotlin line 135");
    let visited = HashSet::new();
    let annotated_bases = linked_map_of();
    todo!("translate WhileExpression at Kotlin line 139");
    return annotated_bases.values.to_list();
}

// Kotlin line 158
fn to_node_resolver_params(receiver: KSClassDeclaration, impl_fqn: String, node_resolver_annotation: KSAnnotation, resolver_base_class: String, logger: KSPLogger) -> Option<Node> {
    let type_name = node_resolver_annotation.string_arg("typeName".to_owned()).unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 164"));
    let is_batching = node_resolver_annotation.bool_arg("isBatching".to_owned()).unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 173"));
    let is_selective = node_resolver_annotation.bool_arg("isSelective".to_owned()).unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 182"));
    return ResolverParams::Node::new(impl_fqn, type_name, resolver_base_class, is_batching, is_selective);
}

// Kotlin line 200
pub fn first_annotation_named(receiver: KSClassDeclaration, simple_name: String) -> Option<KSAnnotation> {
    return annotations.todo!("translate CallExpression at Kotlin line 201");
}

// Kotlin line 206
pub fn string_arg(receiver: KSAnnotation, name: String) -> Option<String> {
    return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 207");
}

// Kotlin line 212
pub fn bool_arg(receiver: KSAnnotation, name: String) -> Option<bool> {
    return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 213");
}

// Kotlin line 218
fn to_field_resolver_params(receiver: KSClassDeclaration, impl_fqn: String, resolver_for_annotation: KSAnnotation, resolver_base_class: String, base_declaration: KSClassDeclaration, logger: KSPLogger) -> Option<Field> {
    let type_name = resolver_for_annotation.string_arg("typeName".to_owned()).unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 225"));
    let field_name = resolver_for_annotation.string_arg("fieldName".to_owned()).unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 234"));
    let is_batching = resolver_for_annotation.bool_arg("isBatching".to_owned()).unwrap_or_else(|| false);
    let is_selective = resolver_for_annotation.bool_arg("isSelective".to_owned()).unwrap_or_else(|| false);
    let resolver_annotation = first_annotation_named(resolver_annotation_name);
    let variables_type_map = variables_type_map();
    let variable_providers = todo!("translate SafeQualifiedExpression at Kotlin line 248").unwrap_or_else(|| vec![]);
    let object_fragment = todo!("translate SafeQualifiedExpression at Kotlin line 250");
    let query_fragment = todo!("translate SafeQualifiedExpression at Kotlin line 251");
    let object_selections = todo!("translate SafeQualifiedExpression at Kotlin line 255");
    let query_selections = todo!("translate SafeQualifiedExpression at Kotlin line 258");
    let context_type_args = todo!("translate SafeQualifiedExpression at Kotlin line 262").or_empty();
    let mut has_arguments = true;
    let mut query_type_name = "Query".to_owned();
    todo!("translate ForExpression at Kotlin line 272");
    let return_type_name = todo!("translate SafeQualifiedExpression at Kotlin line 284");
    return ResolverParams::Field::new(impl_fqn, type_name, field_name, resolver_base_class, is_batching, is_selective, object_selections, query_selections, has_arguments, query_type_name, return_type_name);
}

// Kotlin line 312
fn variable_providers(receiver: KSAnnotation, variables_type_map: HashMap<String, String>) -> Vec<VariableProviderDescriptor> {
    let var_annotations = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 313").unwrap_or_else(|| return vec![]);
    return var_annotations.filter_is_instance().todo!("translate CallExpression at Kotlin line 318");
}

// Kotlin line 342
fn variables_type_map(receiver: KSClassDeclaration) -> HashMap<String, String> {
    let types_list = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 348").unwrap_or_else(|| return HashMap::new());
    return types_list.filter_is_instance().todo!("translate CallExpression at Kotlin line 358").to_map();
}

// Kotlin line 368
pub fn qualified_resolver_name(receiver: KSClassDeclaration, logger: KSPLogger) -> Option<String> {
    if is_local() {
        logger.error_registry_extractor("@Resolver is not supported on local classes: {}".to_owned(), simple_name.as_string());
        return None;
    };
    if qualified_name == None {
        logger.error_registry_extractor("@Resolver must have a qualified name: {}".to_owned(), simple_name.as_string());
        return None;
    };
    return jvm_binary_name();
}

// Kotlin line 388
fn jvm_binary_name(receiver: KSClassDeclaration) -> String {
    let pkg = package_name.as_string();
    let qual_name = require_not_null(qualified_name).as_string();
    if pkg.is_empty() { return qual_name.replace('.', '$') };
    let class_path = qual_name.remove_prefix(format!("{}.", pkg)).replace('.', '$');
    return format!("{}.{}", pkg, class_path);
}

// Kotlin line 401
pub fn extract_grt_package_prefix(class_declarations: Vec<KSClassDeclaration>) -> Option<String> {
    return class_declarations.as_sequence().todo!("translate CallExpression at Kotlin line 409").todo!("translate CallExpression at Kotlin line 410").first_or_null();
}

// Kotlin line 414
fn self_and_nested_classes(receiver: KSClassDeclaration) -> Vec<KSClassDeclaration> { todo!("translate CallExpression at Kotlin line 415") }

// Kotlin line 422
fn resolver_base_pkg(receiver: KSClassDeclaration) -> Option<String> {
    let base = annotated_resolver_base_declarations().single_or_null().unwrap_or_else(|| return None);
    return pkg_from_context_class(base).unwrap_or_else(|| pkg_from_node_resolver_base(base));
}

// Kotlin line 428
fn pkg_from_context_class(base: KSClassDeclaration) -> Option<String> {
    let context_class = base.declarations.filter_is_instance().todo!("translate CallExpression at Kotlin line 431").unwrap_or_else(|| return None);
    return todo!("translate SafeQualifiedExpression at Kotlin line 433");
}

// Kotlin line 447
fn pkg_from_node_resolver_base(base: KSClassDeclaration) -> Option<String> {
    return todo!("translate SafeQualifiedExpression at Kotlin line 448");
}
