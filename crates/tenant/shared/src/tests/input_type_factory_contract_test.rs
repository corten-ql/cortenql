// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/InputTypeFactoryContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 24
pub struct InputTypeFactoryContractTest {
    schema: Inferred,
}

impl InputTypeFactoryContractTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent()) }
    }

    pub fn argument_coordinates_preserve_types_directives_and_literal_defaults(&self) {
        let input = InputTypeFactory::arguments_input_type("SyntheticArguments".to_owned(), "Under_Score_Type".to_owned(), "field_with_underscores".to_owned(), self.schema);
        assert_eq!("SyntheticArguments".to_owned(), input.name);
        assert_eq!(vec!["payload".to_owned(), "count".to_owned(), "nullable".to_owned(), "absent".to_owned()], input.fields.todo!("translate CallExpression at Kotlin line 47"));
        let payload = input.get_field("payload".to_owned());
        assert_eq!("[Payload!]!".to_owned(), GraphQLTypeUtil::simple_print(payload.type_));
        assert_eq!(vec!["both".to_owned()], payload.applied_directives.todo!("translate CallExpression at Kotlin line 50"));
        assert_eq!(BigInteger::value_of(7), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 51")).value);
        assert!(payload.input_field_default_value.is_literal);
        assert_eq!(vec![], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 53")).values);
        assert_eq!(BigInteger::value_of(42), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 54")).value);
        assert!(todo!("translate IsExpression at Kotlin line 55"));
        assert_false(input.get_field("absent".to_owned()).has_set_default_value());
        assert_same(self.schema.schema.get_type("Payload".to_owned()), InputTypeFactory::input_object_input_type("Payload".to_owned(), self.schema));
    }

    pub fn programmatic_defaults_retain_their_external_state_on_synthetic_argument_fields(&self) {
        let query = GraphQLObjectType::new_object()::name("Query".to_owned())::field(GraphQLFieldDefinition::new_field_definition()::name("field".to_owned())::type_(Scalars::graph_ql_string)::argument(GraphQLArgument::new_argument()::name("arg".to_owned())::type_(Scalars::graph_ql_string)::default_value_programmatic("default".to_owned())))::build();
        let programmatic_schema = EngineSchema::new(GraphQLSchema::new_schema()::query(query)::build());
        let input = InputTypeFactory::arguments_input_type("Arguments".to_owned(), "Query".to_owned(), "field".to_owned(), programmatic_schema);
        assert!(input.get_field("arg".to_owned()).input_field_default_value.is_external);
        assert_eq!("default".to_owned(), input.get_field("arg".to_owned()).input_field_default_value.value);
    }

    pub fn coordinate_errors_retain_their_diagnostics(&self) {
        assert_eq!("Type Missing not in schema.".to_owned(), todo!("translate CallExpression at Kotlin line 77").message);
        assert!(todo!("translate PostfixExpression at Kotlin line 80").ends_with("is not an object type.".to_owned()));
        assert_eq!("Field Under_Score_Type.missing not found.".to_owned(), todo!("translate CallExpression at Kotlin line 85").message);
        assert_eq!("No arguments found for field noArgs on type.".to_owned(), todo!("translate CallExpression at Kotlin line 89").message);
        assert_eq!("Type Missing does not exist in schema.".to_owned(), todo!("translate CallExpression at Kotlin line 93").message);
        assert!(todo!("translate PostfixExpression at Kotlin line 96").ends_with("is not an input type.".to_owned()));
    }

    pub fn synthetic_argument_fields_reject_internally_coerced_defaults(&self) {
        let builder = GraphQLInputObjectField::new_input_object_field()::name("value".to_owned())::type_(Scalars::graph_ql_int);
        let error = todo!("translate CallExpression at Kotlin line 107");
        assert!(todo!("translate PostfixExpression at Kotlin line 111").contains("Query.field.value".to_owned()));
    }
}
