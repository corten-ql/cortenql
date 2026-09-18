// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/GraphQLOperationValidatorTest.kt
use std::collections::{HashMap, HashSet};
use crate::resolver_params::OperationDescriptor;
use crate::resolver_params::OperationKind;

// Kotlin line 11
pub struct GraphQLOperationValidatorTest {

}

impl GraphQLOperationValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_query_operation_passes(&self) {
        let errors = validate(format!("query(\{}: ID!) { user(id: \{}) { id name } }", id, id), OperationKind::query);
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn anonymous_shorthand_query_operation_passes(&self) {
        let errors = validate("{ viewer { id } }".to_owned(), OperationKind::query);
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn valid_mutation_operation_passes(&self) {
        let errors = validate("mutation { createUser(name: \"a\") { id } }".to_owned(), OperationKind::mutation);
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn operation_spreading_an_external_fragment_passes(&self) {
        let errors = validate("{ viewer { ...UserFields } }".to_owned(), OperationKind::query, map_of(todo!("translate BinaryExpression at Kotlin line 72")));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn rejects_defer_in_queries_even_when_its_condition_is_false_and_the_selection_is_skipped(&self) {
        let errors = validate("{ viewer { ... on User @skip(if: true) @defer(if: false) { name } } }".to_owned());
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("com.example.TestOperation".to_owned()), errors.to_string());
        assert!(errors.single().contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), errors.to_string());
    }

    pub fn rejects_defer_in_external_fragments_referenced_by_local_query_fragments(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 89").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 93")));
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), errors.to_string());
        assert!(errors.single().contains("in fragment 'Inner' at 1:".to_owned()), errors.to_string());
    }

    pub fn ignores_defer_in_unused_local_and_external_query_fragments(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 104").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 108")));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn rejects_defer_in_mutation_selections(&self) {
        let errors = validate("mutation { createUser(name: \"a\") { ... on User @defer { id } } }".to_owned(), OperationKind::mutation);
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("Operation com.example.TestOperation must resolve synchronously.".to_owned()), errors.to_string());
        assert!(errors.single().contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), errors.to_string());
    }

    pub fn rejects_defer_in_a_mutation_fragment_even_when_its_condition_is_false(&self) {
        let errors = validate("mutation { createUser(name: \"a\") { ...UserFields } }".to_owned(), OperationKind::mutation, map_of(todo!("translate BinaryExpression at Kotlin line 131")));
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("@defer is not allowed in ctx.query or ctx.mutation operations.".to_owned()), errors.to_string());
        assert!(errors.single().contains("in fragment 'UserFields' at 1:".to_owned()), errors.to_string());
    }

    pub fn local_fragment_shadows_a_same_named_external_fragment(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent(), OperationKind::query, map_of(todo!("translate BinaryExpression at Kotlin line 148")));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn multiple_operations_fail(&self) {
        let errors = validate("query A { viewer { id } } query B { viewer { id } }".to_owned(), OperationKind::query);
        assert_eq!(1, errors.len());
        assert!(errors.single().contains("exactly one operation".to_owned()), errors.join_to_string("\n".to_owned()));
    }

    pub fn mutation_declared_on_a_query_from_annotation_fails(&self) {
        let errors = validate("mutation { createUser(name: \"a\") { id } }".to_owned(), OperationKind::query);
        assert_eq!(1, errors.len());
        assert!(errors.single().contains("QueryFromAnnotation".to_owned()), errors.join_to_string("\n".to_owned()));
    }

    pub fn query_declared_on_a_mutation_from_annotation_fails(&self) {
        let errors = validate("{ viewer { id } }".to_owned(), OperationKind::mutation);
        assert_eq!(1, errors.len());
        assert!(errors.single().contains("MutationFromAnnotation".to_owned()), errors.join_to_string("\n".to_owned()));
    }

    pub fn unknown_field_fails_schema_validation(&self) {
        let errors = validate("{ viewer { doesNotExist } }".to_owned(), OperationKind::query);
        assert!(errors.todo!("translate CallExpression at Kotlin line 177"), errors.join_to_string("\n".to_owned()));
    }

    pub fn unknown_field_inside_an_external_fragment_fails_schema_validation(&self) {
        let errors = validate("{ viewer { ...UserFields } }".to_owned(), OperationKind::query, map_of(todo!("translate BinaryExpression at Kotlin line 185")));
        assert!(errors.todo!("translate CallExpression at Kotlin line 187"), errors.join_to_string("\n".to_owned()));
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_fails(&self) {
        let errors = validate("{ viewer { tombstonedName } }".to_owned(), set_of("tombstoned".to_owned()));
        assert_eq!(vec!["@GraphQLOperation on com.example.TestOperation selects User.tombstonedName, which carries @tombstoned. ".to_owned() + "Fields with this directive must not be selected.".to_owned()], errors);
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_inside_an_external_fragment_fails(&self) {
        let errors = validate("{ viewer { ...UserFields } }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 206")), set_of("tombstoned".to_owned()));
        assert!(errors.todo!("translate CallExpression at Kotlin line 209"), errors.join_to_string("\n".to_owned()));
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_in_a_mutation_fails(&self) {
        let errors = validate("mutation { createUser(name: \"a\") { tombstonedName } }".to_owned(), OperationKind::mutation, set_of("tombstoned".to_owned()));
        assert!(errors.todo!("translate CallExpression at Kotlin line 219"), errors.join_to_string("\n".to_owned()));
    }

    pub fn typename_selection_is_ignored_by_the_forbidden_directive_check(&self) {
        let errors = validate("{ __typename viewer { __typename id } }".to_owned(), set_of("tombstoned".to_owned()));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_passes_when_none_are_configured(&self) {
        let errors = validate("{ viewer { tombstonedName } }".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }
}

pub struct GraphQLOperationValidatorTest_Companion {
    test_schema_sdl: String,
    schema: Inferred,
}

impl GraphQLOperationValidatorTest_Companion {
    pub fn new() -> Self {
        Self { test_schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 13").trim_indent(), schema: UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(self.test_schema_sdl)) }
    }

    fn validate(&self, text: String, kind: OperationKind, fragments_by_name: HashMap<String, String>, forbidden_selection_directives: HashSet<String>) -> Vec<String> { vec![].todo!("translate CallExpression at Kotlin line 40") }
}
