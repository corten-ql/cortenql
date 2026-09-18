// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchemaGlassBoxTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::utils_062e958d::BUILTIN_SCALARS;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::utils_062e958d::create_schema_with_source_locations;

// Kotlin line 19
pub struct ToGraphQLSchemaGlassBoxTest {

}

impl ToGraphQLSchemaGlassBoxTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_graph_ql_schema_with_additional_scalars(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent();
        let full_sdl = format!("{}\n{}", builtins, sdl);
        let tdr = SchemaParser::new()::parse(full_sdl);
        let schema = ViaductSchema::from_type_definition_registry(tdr);
        let graphql_schema = schema.to_graph_ql_schema(set_of("Timestamp".to_owned()), set_of("CustomScalar".to_owned(), "AnotherCustomScalar".to_owned()));
        org.junit.jupiter.api.assertions.assert_not_null(graphql_schema.get_type("Timestamp".to_owned()));
        org.junit.jupiter.api.assertions.assert_not_null(graphql_schema.get_type("CustomScalar".to_owned()));
        org.junit.jupiter.api.assertions.assert_not_null(graphql_schema.get_type("AnotherCustomScalar".to_owned()));
    }

    pub fn to_graph_ql_schema_with_only_additional_scalars_no_needed_scalars(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent();
        let full_sdl = format!("{}\n{}", builtins, sdl);
        let tdr = SchemaParser::new()::parse(full_sdl);
        let schema = ViaductSchema::from_type_definition_registry(tdr);
        let graphql_schema = schema.to_graph_ql_schema(HashSet::new(), set_of("CustomScalar1".to_owned(), "CustomScalar2".to_owned()));
        org.junit.jupiter.api.assertions.assert_not_null(graphql_schema.get_type("CustomScalar1".to_owned()));
        org.junit.jupiter.api.assertions.assert_not_null(graphql_schema.get_type("CustomScalar2".to_owned()));
    }

    pub fn custom_named_query_type_should_not_cause_duplicate_type_error(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 87").trim_indent();
        round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn custom_named_mutation_type_should_not_cause_duplicate_type_error(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent();
        round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn custom_named_subscription_type_should_not_cause_duplicate_type_error(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 108").trim_indent();
        round_trip(sdl);
    }

    pub fn all_custom_named_root_types_together(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 119").trim_indent();
        round_trip(sdl);
    }

    pub fn input_type_used_in_multiple_arguments_should_be_cached(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent();
        round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn interface_type_implemented_by_multiple_objects_should_be_cached(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 145").trim_indent();
        round_trip(sdl, set_of("ID".to_owned(), "Int".to_owned()));
    }

    pub fn custom_scalar_used_in_directive_argument_should_have_proper_coercing(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 163").trim_indent();
        round_trip(sdl, set_of("JSON".to_owned()));
    }

    pub fn additional_scalar_used_in_directive_should_work(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 174").trim_indent();
        round_trip(sdl);
    }

    pub fn custom_scalar_with_string_default_value_in_argument(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 184").trim_indent();
        round_trip(sdl, set_of("CustomString".to_owned()));
    }

    pub fn custom_scalar_with_array_value_in_directive(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 194").trim_indent();
        round_trip(sdl);
    }

    pub fn custom_scalar_with_object_value_in_directive(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 204").trim_indent();
        round_trip(sdl);
    }

    pub fn custom_scalars_pass_through_runtime_values_using_contextual_coercing_methods(&self) {
        let tdr = SchemaParser::new()::parse(format!("{}\nscalar JSON\ntype Query { value: JSON }", builtins));
        let schema = ViaductSchema::from_type_definition_registry(tdr)::to_graph_ql_schema(set_of("JSON".to_owned()));
        let coercing = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 216")).coercing;
        let value = map_of(todo!("translate BinaryExpression at Kotlin line 217"));
        let context = GraphQLContext::get_default();
        let serialized = coercing.serialize(value, context, Locale::root);
        let parsed = coercing.parse_value(value, context, Locale::root);
        assert_same(value, serialized);
        assert_same(value, parsed);
    }

    pub fn custom_scalars_preserve_legacy_passthrough_coercing_methods(&self) {
        let tdr = SchemaParser::new()::parse(format!("{}\nscalar JSON\ntype Query { value: JSON }", builtins));
        let schema = ViaductSchema::from_type_definition_registry(tdr)::to_graph_ql_schema(set_of("JSON".to_owned()));
        let coercing = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 232")).coercing;
        let value = map_of(todo!("translate BinaryExpression at Kotlin line 233"));
        let literal = StringValue::new_string_value("legacy".to_owned())::build();
        let serialized = coercing.serialize(value);
        let parsed = coercing.parse_value(value);
        let parsed_literal = coercing.parse_literal(literal);
        assert_same(value, serialized);
        assert_same(value, parsed);
        assert_same(literal, parsed_literal);
    }

    pub fn object_type_with_source_location(&self) {
        let sdl = "type Query { foo: String }".to_owned();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "Query".to_owned());
    }

    pub fn enum_type_with_source_location(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 258").trim_indent();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "Status".to_owned());
    }

    pub fn input_type_with_source_location(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 267").trim_indent();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "Foo".to_owned(), set_of("Int".to_owned()));
    }

    pub fn interface_type_with_source_location(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 276").trim_indent();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "Node".to_owned(), set_of("ID".to_owned()));
    }

    pub fn union_type_with_source_location(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 285").trim_indent();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "FooBar".to_owned());
    }

    pub fn custom_scalar_with_source_location(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 296").trim_indent();
        verify_source_location_preserved(sdl, "schema.graphqls".to_owned(), "DateTime".to_owned(), set_of("DateTime".to_owned()));
    }

    pub fn applied_directive_with_list_argument_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 312").trim_indent();
        round_trip(sdl);
    }

    pub fn applied_directive_with_non_null_list_of_non_null_strings(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 323").trim_indent();
        round_trip(sdl);
    }

    pub fn applied_directive_with_int_argument_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 334").trim_indent();
        round_trip(sdl, set_of("Int".to_owned()));
    }

    pub fn applied_directive_with_boolean_argument_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 343").trim_indent();
        round_trip(sdl);
    }

    pub fn applied_directive_with_enum_argument_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 353").trim_indent();
        round_trip(sdl);
    }

    pub fn applied_directive_with_input_object_argument_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 363").trim_indent();
        round_trip(sdl);
    }

    pub fn multiple_applied_directives_with_different_argument_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 375").trim_indent();
        round_trip(sdl, set_of("Int".to_owned()));
    }
}

pub struct ToGraphQLSchemaGlassBoxTest_Companion {
    builtins: String,
}

impl ToGraphQLSchemaGlassBoxTest_Companion {
    pub fn new() -> Self {
        Self { builtins: todo!("translate StringTemplateExpression at Kotlin line 386").trim_indent() }
    }

    fn round_trip(&self, sdl: String, scalars_needed: HashSet<String>) {
        let full_sdl = format!("{}\n{}", self.builtins, sdl);
        let tdr = todo!("translate TryExpression at Kotlin line 406");
        let expected_graph_ql_schema = SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
        let expected_viaduct_schema = ViaductSchema::from_graph_ql_schema(expected_graph_ql_schema);
        let actual_graph_ql_schema = todo!("translate TryExpression at Kotlin line 418");
        let actual_viaduct_schema = ViaductSchema::from_graph_ql_schema(actual_graph_ql_schema);
        let schema_diff_result = SchemaDiff::new(expected_viaduct_schema, actual_viaduct_schema)::diff();
        schema_diff_result.assert_empty();
        let extra_diff_result = GraphQLSchemaExtraDiff::new(expected_graph_ql_schema, actual_graph_ql_schema)::diff();
        extra_diff_result.assert_empty();
    }

    fn verify_source_location_preserved(&self, sdl: String, source_name: String, type_name: String, scalars_needed: HashSet<String>) {
        let viaduct_schema: ViaductSchema = todo!("translate TryExpression at Kotlin line 455");
        let graphql_schema = todo!("translate TryExpression at Kotlin line 465");
        let type_ = graphql_schema.get_type(type_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 473"));
        let definition = todo!("translate WhenExpression at Kotlin line 475");
        let actual_source_name = todo!("translate SafeQualifiedExpression at Kotlin line 485");
        org.junit.jupiter.api.assertions.assert_eq!(source_name, actual_source_name, format!("Source location for type '{}' should be '{}'", type_name, source_name));
    }
}
