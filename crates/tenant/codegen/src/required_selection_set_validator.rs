// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/RequiredSelectionSetValidator.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::document_parser::DocumentParser;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;
use vd_shared_graphql::viaduct_query_traverser::ViaductQueryTraverser;
use vd_shared_graphql::value_extensions::collect_variable_references_following_fragments;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;
use crate::resolver_params::ResolverParams;

// Kotlin line 34
pub struct RequiredSelectionSetValidator {
    tenant_compilation_schema: GraphQLSchema,
    current_tenant_module: Option<String>,
    pub tenant_compilation_viaduct_schema: Option<ViaductSchema>,
    pub forbidden_selection_directives: HashSet<String>,
    validator: Inferred,
    forbidden_directive_checker: Inferred,
    field_ownership_index: Inferred,
}

impl RequiredSelectionSetValidator {
    pub fn new(tenant_compilation_schema: GraphQLSchema, current_tenant_module: Option<String>, tenant_compilation_viaduct_schema: Option<ViaductSchema>, forbidden_selection_directives: HashSet<String>) -> Self {
        Self { tenant_compilation_schema, current_tenant_module, tenant_compilation_viaduct_schema, forbidden_selection_directives, validator: Validator::new(), forbidden_directive_checker: ForbiddenSelectionDirectiveChecker::new(tenant_compilation_schema, forbidden_selection_directives), field_ownership_index: if current_tenant_module == None {
        FieldOwnershipIndex::empty();
    } else {
        FieldOwnershipIndex::from_viaduct_schema(todo!("translate CallExpression at Kotlin line 69"), todo!("translate CallableReferenceExpression at Kotlin line 72"));
    } }
    }

    pub fn validate(&self, normalized_selections: String, expanded_selections: String, type_name: String, is_query: bool, field: Field, errors: Vec<String>) {
        let normalized_document = todo!("translate TryExpression at Kotlin line 84");
        if normalized_document != None {
            validate_fragment_type(normalized_document, type_name, is_query, field, errors);
        };
        let expanded_document = DocumentParser::parse(expanded_selections);
        if validate_against_schema(expanded_document, field, errors) {
            validate_selected_fields(expanded_document, type_name, field, errors);
        };
    }

    fn validate_fragment_type(&self, normalized_document: Document, type_name: String, is_query: bool, field: Field, errors: Vec<String>) {
        let fragment_type_name = todo!("translate TryExpression at Kotlin line 107");
        if is_query {
            let query_type_name = self.tenant_compilation_schema.query_type.name;
            if is_mutation_execution_parent_type(field.type_name) {
                errors.add(todo!("translate StringTemplateExpression at Kotlin line 119"));
            } else { if fragment_type_name != query_type_name {
                errors.add(todo!("translate StringTemplateExpression at Kotlin line 123"));
            } };
        } else {
            if is_mutation_execution_parent_type(type_name) {
                errors.add(todo!("translate StringTemplateExpression at Kotlin line 128"));
            } else { if fragment_type_name != type_name {
                errors.add(todo!("translate StringTemplateExpression at Kotlin line 131"));
            } };
        };
    }

    fn is_mutation_execution_parent_type(&self, type_name: String) -> bool {
        let mutation_type = self.tenant_compilation_schema.mutation_type.unwrap_or_else(|| return false);
        if type_name == mutation_type.name { return true };
        let visited = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 147");
        return walk_namespace_fields(mutation_type);
    }

    fn validate_against_schema(&self, expanded_document: Document, field: Field, errors: Vec<String>) -> bool {
        let schema_errors = self.validator.validate_document(self.tenant_compilation_schema, expanded_document, todo!("translate LambdaExpression at Kotlin line 171"), Locale::english, QueryComplexityLimits::none).todo!("translate CallExpression at Kotlin line 172");
        schema_errors.todo!("translate CallExpression at Kotlin line 174");
        return schema_errors.is_empty();
    }

    fn validate_selected_fields(&self, expanded_document: Document, type_name: String, field: Field, errors: Vec<String>) {
        let root_parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 194").unwrap_or_else(|| return);
        let fragments = expanded_document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 195").java);
        let entry_fragment = todo!("translate TryExpression at Kotlin line 196");
        let fragments_by_name = fragments.todo!("translate CallExpression at Kotlin line 201");
        let defer_usages = find_defer_usages(entry_fragment, fragments_by_name);
        if defer_usages.is_not_empty() {
            errors.add("@defer is not allowed in required selection sets. ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 206") + todo!("translate StringTemplateExpression at Kotlin line 207"));
        };
        let tenant_local_violations = linked_set_of();
        if self.current_tenant_module != None {
            ViaductQueryTraverser::new_query_traverser()::schema(self.tenant_compilation_schema)::root(entry_fragment)::root_parent_type(root_parent_type)::fragments_by_name(fragments_by_name)::options(QueryTraversalOptions::default_options()::coerce_field_arguments(false))::build()::visit_pre_order(todo!("translate ObjectLiteralExpression at Kotlin line 222"));
        };
        let parent_field_violations = find_parent_field_violations(entry_fragment, root_parent_type, fragments_by_name);
        tenant_local_violations.todo!("translate CallExpression at Kotlin line 231");
        parent_field_violations.directives_by_field.todo!("translate CallExpression at Kotlin line 238");
        parent_field_violations.variables_by_field.todo!("translate CallExpression at Kotlin line 245");
        self.forbidden_directive_checker.violations(entry_fragment, root_parent_type, fragments_by_name).todo!("translate CallExpression at Kotlin line 252");
    }

    fn find_tenant_local_violation(&self) -> Option<TenantLocalFieldAccessViolation> {
        let tenant_module = self.current_tenant_module.unwrap_or_else(|| return None);
        if !field_definition.is_tenant_local_field() { return None };
        let owner = self.field_ownership_index.owner_of(fields_container.name, field.name);
        return if owner == tenant_module { None } else { TenantLocalFieldAccessViolation::new(field_coordinate(), owner) };
    }

    fn find_parent_field_violations(&self, entry_fragment: FragmentDefinition, root_parent_type: GraphQLCompositeType, fragments_by_name: HashMap<String, FragmentDefinition>) -> ParentFieldViolations {
        let violations = ParentFieldViolations::new();
        todo!("translate NamedFunction at Kotlin line 272");
        walk(entry_fragment.selection_set, root_parent_type, entry_fragment.directives, set_of(entry_fragment.name), false);
        return violations;
    }
}

pub struct RequiredSelectionSetValidator_Companion {
    tenant_local_directive_name: Inferred,
    filtered_errors: Inferred,
    compilation_schema_related_errors: Inferred,
}

impl RequiredSelectionSetValidator_Companion {
    pub fn new() -> Self {
        Self { tenant_local_directive_name: DefaultSchemaFactory::default_directive::tenant_local::directive_name, filtered_errors: set_of(ValidationErrorType::unused_fragment), compilation_schema_related_errors: set_of(ValidationErrorType::field_undefined, ValidationErrorType::unknown_type, ValidationErrorType::fragment_type_condition_invalid, ValidationErrorType::inline_fragment_type_condition_invalid) }
    }

    fn is_tenant_local_field(&self) -> bool { has_applied_directive(self.tenant_local_directive_name) }

    fn field_coordinate(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 348") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequiredSelectionSetValidator_TenantLocalFieldAccessViolation {
    pub field_coordinate: String,
    pub owner: Option<String>,
}

impl RequiredSelectionSetValidator_TenantLocalFieldAccessViolation {
    pub fn new(field_coordinate: String, owner: Option<String>) -> Self {
        Self { field_coordinate, owner }
    }
}

pub struct RequiredSelectionSetValidator_ParentFieldViolations {
    pub directives_by_field: Inferred,
    pub variables_by_field: Inferred,
}

impl RequiredSelectionSetValidator_ParentFieldViolations {
    pub fn new() -> Self {
        Self { directives_by_field: linked_map_of(), variables_by_field: linked_map_of() }
    }
}

pub struct RequiredSelectionSetValidator_FieldOwnershipIndex {
    owners_by_field_coordinate: HashMap<(String, String), Option<String>>,
}

impl RequiredSelectionSetValidator_FieldOwnershipIndex {
    pub fn new(owners_by_field_coordinate: HashMap<(String, String), Option<String>>) -> Self {
        Self { owners_by_field_coordinate }
    }

    pub fn owner_of(&self, type_name: String, field_name: String) -> Option<String> { self.owners_by_field_coordinate[todo!("translate BinaryExpression at Kotlin line 367")] }
}

pub struct RequiredSelectionSetValidator_FieldOwnershipIndex_Companion {

}

impl RequiredSelectionSetValidator_FieldOwnershipIndex_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) -> FieldOwnershipIndex { FieldOwnershipIndex::new(HashMap::new()) }

    pub fn from_viaduct_schema(&self, schema: ViaductSchema, module_name_from_source_name: Box<dyn Fn(Option<String>) -> Option<String>>) -> FieldOwnershipIndex {
        let owners_by_field_coordinate = HashMap::new();
        schema.types.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 379").todo!("translate CallExpression at Kotlin line 380");
        return FieldOwnershipIndex::new(owners_by_field_coordinate);
    }
}

// Kotlin line 390
pub fn module_name_from_source_regexes() -> Inferred { vec![Regex::new(todo!("translate StringTemplateExpression at Kotlin line 391")), Regex::new(todo!("translate StringTemplateExpression at Kotlin line 392")), Regex::new(todo!("translate StringTemplateExpression at Kotlin line 393"))] }

// Kotlin line 396
pub fn module_name_from_source_name(source_name: Option<String>) -> Option<String> {
    todo!("translate SafeQualifiedExpression at Kotlin line 397");
    todo!("translate ForExpression at Kotlin line 398");
    return None;
}

// Kotlin line 405
pub fn module_name_from_source_name(source_name: Option<String>, module_name_from_source_regex: Regex) -> Option<String> {
    if source_name == None { return None };
    let normalized_source_name = source_name.replace('\\', '/');
    let raw_module_name = todo!("translate SafeQualifiedExpression at Kotlin line 411").unwrap_or_else(|| return None);
    return raw_module_name.replace('.', '/');
}
