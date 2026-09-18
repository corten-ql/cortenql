// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/test/SchemaDiffTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::gj_schema_raw::gj_schema_raw_from_registry;
use crate::utils::to_type_expr;

// Kotlin line 14
pub struct SchemaDiffTest {
    integral_scalars_sdl: String,
}

impl SchemaDiffTest {
    pub fn new() -> Self {
        Self { integral_scalars_sdl: todo!("translate StringTemplateExpression at Kotlin line 474").trim_indent() }
    }

    pub fn should_detect_source_location_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(MultiSourceReader::new_multi_source_reader()::string("scalar Foo".to_owned(), "file1.graphql".to_owned())::build()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(MultiSourceReader::new_multi_source_reader()::string("scalar Foo".to_owned(), "file2.graphql".to_owned())::build()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SOURCE_LOCATION_AGREES".to_owned()));
    }

    pub fn should_ignore_source_location_disagreement_when_source_locations_are_disabled(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(MultiSourceReader::new_multi_source_reader()::string("scalar Foo".to_owned(), "file1.graphql".to_owned())::build()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(MultiSourceReader::new_multi_source_reader()::string("scalar Foo".to_owned(), "file2.graphql".to_owned())::build()));
        let checker = SchemaDiff::new(expected_schema, actual_schema, false)::diff();
        assert!(checker.to_list_of_errors().is_empty());
    }

    pub fn should_ignore_extension_structure_and_repeated_query_scope_directives_when_disabled(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 70").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 81").trim_indent()));
        let strict_checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        assert!(strict_checker.to_list_of_errors().todo!("translate CallExpression at Kotlin line 93"));
        let semantic_checker = SchemaDiff::new(expected_schema, actual_schema, false, false)::diff();
        assert!(semantic_checker.to_list_of_errors().is_empty());
    }

    pub fn should_still_detect_field_disagreement_when_extension_structure_is_disabled(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 109").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema, false, false)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.todo!("translate CallExpression at Kotlin line 136"));
    }

    pub fn should_detect_missing_type(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("scalar Foo\nscalar Bar".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("scalar Foo".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SAME_TYPE_NAMES".to_owned()));
    }

    pub fn should_detect_type_kind_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("scalar Foo".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("enum Foo { A B }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("DEF_CLASS_AGREE".to_owned()));
    }

    pub fn should_detect_enum_value_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("enum Status { ACTIVE INACTIVE PENDING }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("enum Status { ACTIVE PENDING }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 185"));
    }

    pub fn should_detect_field_name_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type User { id: ID! name: String email: String }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type User { id: ID! email: String }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 202"));
    }

    pub fn should_detect_field_argument_name_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { user(id: ID!): String }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { user(userId: ID!): String }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SAME_ARG_NAMES".to_owned()));
    }

    pub fn should_detect_field_argument_type_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { user(id: ID!): String }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { user(id: String!): String }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("ARG_TYPE_AGREE".to_owned()));
    }

    pub fn should_detect_input_field_name_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String age: Int email: String }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String email: String }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 251"));
    }

    pub fn should_detect_interface_implementation_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 258").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 269").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 282"));
    }

    pub fn should_detect_union_member_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 289").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 300").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 313"));
    }

    pub fn should_detect_directive_name_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 320").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 330").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SAME_DIRECTIVE_NAMES".to_owned()));
    }

    pub fn should_detect_directive_argument_name_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 348").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 357").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SAME_DIRECTIVE_ARG_NAMES".to_owned()));
    }

    pub fn should_detect_input_field_default_value_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String age: Int = 18 }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String age: Int = 21 }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 384"));
    }

    pub fn should_detect_field_argument_default_value_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { field: String users(limit: Int = 10): [String] }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("type Query { field: String users(limit: Int = 20): [String] }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 401"));
    }

    pub fn should_detect_has_default_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String age: Int = 18 }".to_owned()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse("input UserInput { name: String age: Int }".to_owned()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 418"));
    }

    pub fn should_detect_applied_directive_disagreement_on_field(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 425").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 434").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("SAME_DIRECTIVE_NAMES".to_owned()));
    }

    pub fn should_detect_applied_directive_argument_value_disagreement(&self) {
        let expected_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 451").trim_indent()));
        let actual_schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 460").trim_indent()));
        let checker = SchemaDiff::new(expected_schema, actual_schema)::diff();
        let errors = checker.to_list_of_errors();
        assert_eq!(1, errors.len());
        assert!(errors[0].contains("ARG_VALUE_AGREES".to_owned()));
    }

    pub fn are_values_equal_should_compare_int_value_and_string_value_for_byte_scalar(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let byte_type = todo!("translate PostfixExpression at Kotlin line 485").as_type_expr();
        let diff = SchemaDiff::new(schema, schema);
        let int_value = ViaductSchema::int_literal::of("42".to_owned());
        let string_value = ViaductSchema::string_literal::of("42".to_owned());
        assert!(diff.are_values_equal(int_value, string_value, byte_type));
        assert!(diff.are_values_equal(string_value, int_value, byte_type));
    }

    pub fn are_values_equal_should_compare_int_value_and_string_value_for_short_scalar(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let short_type = todo!("translate PostfixExpression at Kotlin line 498").as_type_expr();
        let diff = SchemaDiff::new(schema, schema);
        let int_value = ViaductSchema::int_literal::of("1000".to_owned());
        let string_value = ViaductSchema::string_literal::of("1000".to_owned());
        assert!(diff.are_values_equal(int_value, string_value, short_type));
        assert!(diff.are_values_equal(string_value, int_value, short_type));
    }

    pub fn are_values_equal_should_compare_int_value_and_string_value_for_long_scalar(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let long_type = todo!("translate PostfixExpression at Kotlin line 511").as_type_expr();
        let diff = SchemaDiff::new(schema, schema);
        let int_value = ViaductSchema::int_literal::of("9223372036854775807".to_owned());
        let string_value = ViaductSchema::string_literal::of("9223372036854775807".to_owned());
        assert!(diff.are_values_equal(int_value, string_value, long_type));
        assert!(diff.are_values_equal(string_value, int_value, long_type));
    }

    pub fn are_values_equal_should_detect_different_integral_values(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let int_type = todo!("translate PostfixExpression at Kotlin line 524").as_type_expr();
        let diff = SchemaDiff::new(schema, schema);
        let int_value1 = ViaductSchema::int_literal::of("42".to_owned());
        let int_value2 = ViaductSchema::int_literal::of("43".to_owned());
        let string_value = ViaductSchema::string_literal::of("43".to_owned());
        assert_false(diff.are_values_equal(int_value1, int_value2, int_type));
        assert_false(diff.are_values_equal(int_value1, string_value, int_type));
    }

    pub fn are_values_equal_should_compare_single_level_lists_of_integral_values(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let list_type = schema.to_type_expr("!!".to_owned(), "Long".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let int_values = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("10".to_owned()), ViaductSchema::int_literal::of("20".to_owned()), ViaductSchema::int_literal::of("30".to_owned())]);
        let string_values = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("10".to_owned()), ViaductSchema::string_literal::of("20".to_owned()), ViaductSchema::string_literal::of("30".to_owned())]);
        assert!(diff.are_values_equal(int_values, string_values, list_type));
        assert!(diff.are_values_equal(string_values, int_values, list_type));
    }

    pub fn are_values_equal_should_detect_different_list_lengths(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let list_type = schema.to_type_expr("!!".to_owned(), "Int".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let list1 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("10".to_owned()), ViaductSchema::int_literal::of("20".to_owned())]);
        let list2 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("10".to_owned()), ViaductSchema::int_literal::of("20".to_owned()), ViaductSchema::int_literal::of("30".to_owned())]);
        assert_false(diff.are_values_equal(list1, list2, list_type));
    }

    pub fn are_values_equal_should_detect_different_list_elements(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let list_type = schema.to_type_expr("!!".to_owned(), "Long".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let list1 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("10".to_owned()), ViaductSchema::int_literal::of("20".to_owned())]);
        let list2 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("10".to_owned()), ViaductSchema::int_literal::of("21".to_owned())]);
        assert_false(diff.are_values_equal(list1, list2, list_type));
    }

    pub fn are_values_equal_should_compare_nested_lists_of_integral_values(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let nested_list_type = schema.to_type_expr("!!!".to_owned(), "Byte".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let inner_list1a = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())]);
        let inner_list1b = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("3".to_owned()), ViaductSchema::int_literal::of("4".to_owned())]);
        let outer_list1 = ViaductSchema::list_literal::of(vec![inner_list1a, inner_list1b]);
        let inner_list2a = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("1".to_owned()), ViaductSchema::string_literal::of("2".to_owned())]);
        let inner_list2b = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("3".to_owned()), ViaductSchema::string_literal::of("4".to_owned())]);
        let outer_list2 = ViaductSchema::list_literal::of(vec![inner_list2a, inner_list2b]);
        assert!(diff.are_values_equal(outer_list1, outer_list2, nested_list_type));
    }

    pub fn are_values_equal_should_detect_different_nested_list_depths(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let nested_list_type = schema.to_type_expr("!!!".to_owned(), "Short".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let inner_list1a = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        let inner_list1b = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("2".to_owned()), ViaductSchema::int_literal::of("3".to_owned())]);
        let outer_list1 = ViaductSchema::list_literal::of(vec![inner_list1a, inner_list1b]);
        let inner_list2a = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("1".to_owned())]);
        let inner_list2b = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("2".to_owned())]);
        let outer_list2 = ViaductSchema::list_literal::of(vec![inner_list2a, inner_list2b]);
        assert_false(diff.are_values_equal(outer_list1, outer_list2, nested_list_type));
    }

    pub fn are_values_equal_should_handle_empty_lists(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let list_type = schema.to_type_expr("!!".to_owned(), "Int".to_owned());
        let diff = SchemaDiff::new(schema, schema);
        let empty_list1 = ViaductSchema::list_literal::of(vec![]);
        let empty_list2 = ViaductSchema::list_literal::of(vec![]);
        assert!(diff.are_values_equal(empty_list1, empty_list2, list_type));
    }

    pub fn are_values_equal_should_handle_null_values(&self) {
        let schema = gj_schema_raw_from_registry(SchemaParser::new()::parse(self.integral_scalars_sdl));
        let int_type = todo!("translate PostfixExpression at Kotlin line 722").as_type_expr();
        let diff = SchemaDiff::new(schema, schema);
        assert!(diff.are_values_equal(None, None, int_type));
        assert_false(diff.are_values_equal(None, ViaductSchema::int_literal::of("42".to_owned()), int_type));
        assert_false(diff.are_values_equal(ViaductSchema::int_literal::of("42".to_owned()), None, int_type));
    }
}
