// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchemaDefaultValueTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::schema_diff::SchemaDiff;

// Kotlin line 23
pub struct ToGraphQLSchemaDefaultValueTest {

}

impl ToGraphQLSchemaDefaultValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn argument_with_empty_string_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 34");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_string_containing_special_characters(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 40");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_unicode_string_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 46");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_zero_int_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 54");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_positive_int_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 60");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_negative_int_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 66");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_large_int_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 72");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_zero_float_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 80");
        verify_default_value_round_trip(sdl, set_of("Float".to_owned()));
    }

    pub fn argument_with_positive_float_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 86");
        verify_default_value_round_trip(sdl, set_of("Float".to_owned()));
    }

    pub fn argument_with_negative_float_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 92");
        verify_default_value_round_trip(sdl, set_of("Float".to_owned()));
    }

    pub fn argument_with_scientific_notation_float_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 98");
        verify_default_value_round_trip(sdl, set_of("Float".to_owned()));
    }

    pub fn argument_with_true_boolean_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 106");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_false_boolean_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 112");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_null_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 120");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_null_default_for_nullable_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 126");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn input_field_with_null_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_empty_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 143");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_single_element_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 149");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_multiple_element_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 155");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_int_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 161");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_nested_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 167");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_list_containing_null(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 173");
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_deeply_nested_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 179");
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_enum_default_value(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 187").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn input_field_with_enum_default_value(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 196").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_list_of_enum_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_simple_object_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 217").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_object_default_with_string_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 226").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn argument_with_object_default_with_multiple_fields(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 235").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_nested_object_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 248").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_object_containing_list_field_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 258").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn argument_with_object_containing_null_field_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 267").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn deeply_nested_object_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 276").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn input_field_with_string_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 289").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn input_field_with_int_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 298").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn input_field_with_list_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 307").trim_indent();
        verify_default_value_round_trip(sdl);
    }

    pub fn input_field_with_nested_input_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 316").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn multiple_input_fields_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 326").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn complex_schema_with_various_default_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 342").trim_indent();
        verify_default_value_round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn to_graph_ql_schema_preserves_string_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 377");
        let schema = parse_and_convert(sdl);
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 381");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        todo!("translate BinaryExpression at Kotlin line 385");
    }

    pub fn to_graph_ql_schema_preserves_int_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 390");
        let schema = parse_and_convert(sdl, set_of("Int".to_owned()));
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 394");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        todo!("translate BinaryExpression at Kotlin line 398");
    }

    pub fn to_graph_ql_schema_preserves_float_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 403");
        let schema = parse_and_convert(sdl, set_of("Float".to_owned()));
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 407");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        todo!("translate BinaryExpression at Kotlin line 411");
    }

    pub fn to_graph_ql_schema_preserves_boolean_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 416");
        let schema = parse_and_convert(sdl);
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 420");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        todo!("translate BinaryExpression at Kotlin line 424");
    }

    pub fn to_graph_ql_schema_preserves_null_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 429");
        let schema = parse_and_convert(sdl);
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 433");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
    }

    pub fn to_graph_ql_schema_preserves_array_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 441");
        let schema = parse_and_convert(sdl, set_of("Int".to_owned()));
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("arg".to_owned());
        todo!("translate BinaryExpression at Kotlin line 445");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        let array_value = default_value;
        todo!("translate BinaryExpression at Kotlin line 450");
        todo!("translate BinaryExpression at Kotlin line 451");
    }

    pub fn to_graph_ql_schema_preserves_object_value_argument_default(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 456").trim_indent();
        let schema = parse_and_convert(sdl, set_of("Int".to_owned()));
        let arg = schema.query_type.get_field_definition("foo".to_owned()).get_argument("point".to_owned());
        todo!("translate BinaryExpression at Kotlin line 463");
        let default_value = arg.argument_default_value.value;
        default_value.should_be_instance_of();
        let object_value = default_value;
        todo!("translate BinaryExpression at Kotlin line 468");
        let x_field = object_value.object_fields.todo!("translate CallExpression at Kotlin line 470");
        x_field.should_not_be_null();
        todo!("translate BinaryExpression at Kotlin line 472");
        let y_field = object_value.object_fields.todo!("translate CallExpression at Kotlin line 474");
        y_field.should_not_be_null();
        todo!("translate BinaryExpression at Kotlin line 476");
    }

    pub fn to_graph_ql_schema_preserves_input_field_default_value(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 481").trim_indent();
        let schema = parse_and_convert(sdl, set_of("Int".to_owned()));
        let config_type = schema.get_type_as("Config".to_owned());
        let limit_field = config_type.get_field_definition("limit".to_owned());
        todo!("translate BinaryExpression at Kotlin line 489");
        let default_value = limit_field.input_field_default_value.value;
        default_value.should_be_instance_of();
        todo!("translate BinaryExpression at Kotlin line 493");
    }
}

pub struct ToGraphQLSchemaDefaultValueTest_Companion {

}

impl ToGraphQLSchemaDefaultValueTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn verify_default_value_round_trip(&self, sdl: String, scalars_needed: HashSet<String>) {
        let tdr = SchemaParser::new()::parse(sdl);
        let expected_graph_ql_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let expected_viaduct_schema = ViaductSchema::from_graph_ql_schema(expected_graph_ql_schema);
        let actual_graph_ql_schema = expected_viaduct_schema.to_graph_ql_schema(scalars_needed);
        let actual_viaduct_schema = ViaductSchema::from_graph_ql_schema(actual_graph_ql_schema);
        let schema_diff_result = SchemaDiff::new(expected_viaduct_schema, actual_viaduct_schema)::diff();
        schema_diff_result.assert_empty();
        let extra_diff_result = GraphQLSchemaExtraDiff::new(expected_graph_ql_schema, actual_graph_ql_schema)::diff();
        extra_diff_result.assert_empty();
    }

    fn parse_and_convert(&self, sdl: String, scalars_needed: HashSet<String>) -> GraphQLSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        let original_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let viaduct_schema = ViaductSchema::from_graph_ql_schema(original_schema);
        return viaduct_schema.to_graph_ql_schema(scalars_needed);
    }
}
