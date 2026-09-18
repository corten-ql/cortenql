// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/InputTypeFactoryTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::api_test_schema::ApiTestSchema;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 21
pub struct InputTypeFactoryTest {
    schema: Inferred,
}

impl InputTypeFactoryTest {
    pub fn new() -> Self {
        Self { schema: ApiTestSchema::schema }
    }

    pub fn arguments_input_type_with_explicit_params_succeeds_for_simple_names(&self) {
        let input = InputTypeFactory::arguments_input_type("O2_ArgumentedField_Arguments".to_owned(), "O2".to_owned(), "argumentedField".to_owned(), self.schema);
        assert_eq!("O2_ArgumentedField_Arguments".to_owned(), input.name);
        assert_eq!(4, input.fields.len());
    }

    pub fn arguments_input_type_with_explicit_params_succeeds_for_underscore_type_names(&self) {
        let input = InputTypeFactory::arguments_input_type("Under_Score_SomeField_Arguments".to_owned(), "Under_Score".to_owned(), "someField".to_owned(), self.schema);
        assert_eq!("Under_Score_SomeField_Arguments".to_owned(), input.name);
        assert_eq!(2, input.fields.len());
        let string_arg_type = input.get_field("stringArg".to_owned()).type_;
        assert!(todo!("translate IsExpression at Kotlin line 44"));
        assert_eq!("String".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 45")).name);
    }

    pub fn arguments_input_type_preserves_literal_and_programmatic_defaults(&self) {
        let field = GraphQLFieldDefinition::new_field_definition()::name("field".to_owned())::type_(Scalars::graph_ql_string)::argument(GraphQLArgument::new_argument()::name("literal".to_owned())::type_(Scalars::graph_ql_int)::default_value_literal(IntValue::new(BigInteger::one)))::argument(GraphQLArgument::new_argument()::name("external".to_owned())::type_(Scalars::graph_ql_int)::default_value_programmatic(2))::argument(GraphQLArgument::new_argument()::name("externalNull".to_owned())::type_(Scalars::graph_ql_string)::default_value_programmatic(None))::argument(GraphQLArgument::new_argument()::name("required".to_owned())::type_(GraphQLNonNull::non_null(Scalars::graph_ql_string)))::build();
        let source = EngineSchema::new(GraphQLSchema::new_schema()::query(GraphQLObjectType::new_object()::name("Query".to_owned())::field(field))::build());
        let input = InputTypeFactory::arguments_input_type("Query_Field_Arguments".to_owned(), "Query".to_owned(), "field".to_owned(), source);
        assert!(input.get_field("literal".to_owned()).input_field_default_value.is_literal);
        assert_eq!(BigInteger::one, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 74")).value);
        assert!(input.get_field("external".to_owned()).input_field_default_value.is_external);
        assert_eq!(2, input.get_field("external".to_owned()).input_field_default_value.value);
        assert!(input.get_field("externalNull".to_owned()).input_field_default_value.is_external);
        assert_eq!(None, input.get_field("externalNull".to_owned()).input_field_default_value.value);
        assert_false(input.get_field("required".to_owned()).has_set_default_value());
    }

    pub fn arguments_input_type_with_explicit_params_type_not_in_schema_throws_iae(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 84");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 87").unwrap_or_else(|| false));
    }

    pub fn arguments_input_type_with_explicit_params_field_not_found_throws_iae(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 92");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 95").unwrap_or_else(|| false));
    }

    pub fn arguments_input_type_with_explicit_params_field_without_arguments_throws_iae(&self) {
        todo!("translate CallExpression at Kotlin line 100");
    }

    pub fn input_object_input_type_with_valid_name_succeeds(&self) {
        let input_type = InputTypeFactory::input_object_input_type("Input1".to_owned(), self.schema);
        assert_eq!("Input1".to_owned(), input_type.name);
        assert!(input_type.fields.is_not_empty());
    }

    pub fn input_object_input_type_with_type_not_in_schema_throws_iae(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 116");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 119").unwrap_or_else(|| false));
    }

    pub fn input_object_input_type_with_non_input_type_throws_iae(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 125");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 128").unwrap_or_else(|| false));
    }

    pub fn input_object_input_type_with_empty_string_throws_iae(&self) {
        todo!("translate CallExpression at Kotlin line 133");
    }
}
