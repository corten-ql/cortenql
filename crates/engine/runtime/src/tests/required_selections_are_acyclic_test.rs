// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsAreAcyclicTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::selection_set_variable::FromQueryFieldVariable;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 16
pub struct RequiredSelectionsAreAcyclicTest {

}

impl RequiredSelectionsAreAcyclicTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_no_required_selections(&self) {
        assert_valid("type Subject { x: Int }".to_owned(), MockRequiredSelectionSetRegistry::empty);
    }

    pub fn valid_dependency_on_nested_sibling(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 33"), "obj { x }".to_owned())::build());
    }

    pub fn valid_interleaved_sibling(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 41").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 46"), "obj { x }".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 47"), "obj { y }".to_owned())::build());
    }

    pub fn valid_required_selection_sets_on_sub_selections(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 60"), "y z".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 61"), "obj { y }".to_owned())::build());
    }

    pub fn valid_required_selection_sets_on_sub_selections_with_nested_fields(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 69").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 74"), "y { a } z".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 75"), "h".to_owned())::build());
    }

    pub fn valid_concrete_system_coordinate(&self) {
        assert_valid("type Subject { x: Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 85"), "__typename".to_owned())::build());
    }

    pub fn valid_selections_on_recursive_object(&self) {
        assert_valid("type Subject { subj: Subject x: Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 95"), "subj { subj { subj { __typename } } }".to_owned())::build());
    }

    pub fn valid_required_selections_on_co_recursive_objects(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 103").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 108"), "other { subj { other { subj { __typename } } } }".to_owned())::build());
    }

    pub fn valid_required_selections_on_co_recursive_objects_1(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 116").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 121"), "obj { subj { obj { subj { __typename } } } }".to_owned())::build());
    }

    pub fn valid_required_selections_on_co_recursive_objects_2(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 129").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 134"), "obj { subj { y } }".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 135"), "obj { subj { __typename } }".to_owned())::build());
    }

    pub fn valid_abstract_system_coordinate(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 148"), "u { __typename }".to_owned())::build());
    }

    pub fn valid_type_checker_basic(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 156"), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Subject".to_owned(), "x foo { y }".to_owned())::build());
    }

    pub fn valid_type_checker_references_field_of_own_type_without_resolver(&self) {
        assert_valid("type Subject { x: Int s: Subject }".to_owned(), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Subject".to_owned(), "s { x }".to_owned())::build());
    }

    pub fn invalid_recursion_via_self(&self) {
        assert_invalid("type Subject { x: Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 181"), "x".to_owned())::build());
    }

    pub fn invalid_recursion_via_interface(&self) {
        assert_invalid(todo!("translate StringTemplateExpression at Kotlin line 189").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 194"), "iface { x }".to_owned())::build());
    }

    pub fn invalid_recursion_via_interface_2(&self) {
        assert_invalid(todo!("translate StringTemplateExpression at Kotlin line 202").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 207"), "iface { ... on Subject { x } }".to_owned())::build());
    }

    pub fn invalid_recursion_via_union(&self) {
        assert_invalid(todo!("translate StringTemplateExpression at Kotlin line 215").trim_indent(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 220"), "union { ... on Subject { x } }".to_owned())::build());
    }

    pub fn invalid_cycle_through_query_selections(&self) {
        assert_invalid("extend type Query { i:Int, f:Foo } type Foo { c:Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 230"), "f { c }".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 231"), "i".to_owned())::build());
    }

    pub fn valid_non_cycle_through_type_checker_field_resolver_field_checker(&self) {
        assert_valid(todo!("translate StringTemplateExpression at Kotlin line 239").trim_indent(), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Foo".to_owned(), "s".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 245"), "i".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 246"), "f { i }".to_owned())::build());
    }

    pub fn invalid_type_checker_query_selections_object_selections(&self) {
        assert_invalid(todo!("translate StringTemplateExpression at Kotlin line 254").trim_indent(), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Foo".to_owned(), "s".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 260"), "i".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 261"), "f { i }".to_owned())::build());
    }

    pub fn invalid_type_checker_query_selections_field_checker_object_selections(&self) {
        assert_invalid(todo!("translate StringTemplateExpression at Kotlin line 269").trim_indent(), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Foo".to_owned(), "s".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 275"), "i".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 276"), "b".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 277"), "f { i }".to_owned())::build());
    }

    pub fn invalid_type_checker_references_resolver_with_own_type_in_rss(&self) {
        assert_invalid("type Subject { x: Int s: Subject }".to_owned(), MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Subject".to_owned(), "x".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 288"), "s { x }".to_owned())::build());
    }

    pub fn invalid_cycle_through_type_checker_field_checker_resolver(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 296").trim_indent());
        let registry = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Foo".to_owned(), "a".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 303"), "b".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 304"), "a".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 306");
    }

    pub fn valid_from_query_field_variable_without_cycle(&self) {
        todo!("translate CallExpression at Kotlin line 315");
    }

    pub fn valid_from_object_field_variable_without_cycle(&self) {
        todo!("translate CallExpression at Kotlin line 340");
    }

    pub fn invalid_recursion_via_variable_resolver_required_selections(&self) {
        assert_invalid("type Subject { a(x:Int):Int, b(x:Int):Int, c(x:Int):Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 369"), format!("c(x:\{})", varx), VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Subject".to_owned(), "b(x:1)".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("varx".to_owned(), "b".to_owned())], false))::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 381"), format!("c(x:\{})", varx), VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Subject".to_owned(), "a(x:2)".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("varx".to_owned(), "a".to_owned())], false))::build());
    }

    pub fn invalid_recursion_via_from_query_field_variable_required_selections(&self) {
        assert_invalid("extend type Query { a(x:Int):Int, b(x:Int):Int } type Subject { field(x:Int):Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 405"), format!("field(x:\{})", varx), VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Subject".to_owned()), SelectionsParser::parse("Query".to_owned(), "b(x:1)".to_owned()), vec![FromQueryFieldVariable::new("varx".to_owned(), "b".to_owned())], false))::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 418"), format!("a(x:\{})", vary), VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Query".to_owned()), SelectionsParser::parse("Query".to_owned(), "a(x:2)".to_owned()), vec![FromQueryFieldVariable::new("vary".to_owned(), "a".to_owned())], false))::build());
    }

    pub fn invalid_mixed_object_and_query_field_variable_cycle(&self) {
        assert_invalid("extend type Query { queryField(x:Int):Int } type Subject { a(x:Int):Int, b(x:Int):Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 443"), format!("a(x:\{})", varx), VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Subject".to_owned()), SelectionsParser::parse("Query".to_owned(), "queryField(x:1)".to_owned()), vec![FromQueryFieldVariable::new("varx".to_owned(), "queryField".to_owned())], false))::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 455"), format!("queryField(x:\{})", vary), VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Subject".to_owned(), "b(x:2)".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("vary".to_owned(), "b".to_owned())], false))::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 466"), format!("a(x:\{})", varz), VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Subject".to_owned(), "a(x:3)".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("varz".to_owned(), "a".to_owned())], false))::build());
    }

    pub fn invalid_cycle_with_field_checker_resolver_and_variables(&self) {
        assert_invalid("type Subject { a(x:Int):Int, b:Int, c(x:Int):Int }".to_owned(), MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 489"), "b".to_owned())::field_resolver_entry_for_type("Subject".to_owned(), todo!("translate BinaryExpression at Kotlin line 492"), format!("c(x:\{})", varx), VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Subject".to_owned(), "a(x:1)".to_owned()), None, vec![FromObjectFieldVariable::new("varx".to_owned(), "a".to_owned())], false))::build());
    }

    pub fn error_message_for_malformed_selection_set_includes_text_of_that_selection_set(&self) {
        let bad_selection_set = "{ someUniqueText {} }".to_owned();
        let err = todo!("translate CallExpression at Kotlin line 510");
        if !todo!("translate PostfixExpression at Kotlin line 518").contains(bad_selection_set) {
            fail(todo!("translate StringTemplateExpression at Kotlin line 519"));
        };
    }

    fn assert_valid(&self, sdl: String, registry: MockRequiredSelectionSetRegistry) {
        todo!("translate CallExpression at Kotlin line 532");
    }

    fn assert_invalid(&self, sdl: String, registry: MockRequiredSelectionSetRegistry) {
        todo!("translate CallExpression at Kotlin line 545");
    }

    fn validate_all(&self, sdl: String, registry: MockRequiredSelectionSetRegistry) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 566").trim_indent());
        RequiredSelectionsAreAcyclic::new(schema);
        let coord_to_validate = registry.entries.todo!("translate CallExpression at Kotlin line 574").to_set();
        coord_to_validate.todo!("translate CallExpression at Kotlin line 581");
    }

    fn validate_one(&self, schema: EngineSchema, registry: MockRequiredSelectionSetRegistry, coord: TypeOrFieldCoordinate) {
        let validator = RequiredSelectionsAreAcyclic::new(schema);
        let ctx = RequiredSelectionsValidationCtx::new(coord.first, coord.second, registry);
        validator.validate(ctx);
    }
}
