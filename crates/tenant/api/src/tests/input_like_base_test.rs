// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/InputLikeBaseTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::mocks::test_global_id;
use crate::field::is_present;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::coordinate::gj;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_mapping::ir::IR;

// Kotlin line 55
pub struct InputLikeBaseTest {
    gql_schema: Inferred,
    internal_context: Inferred,
    execution_context: Inferred,
}

impl InputLikeBaseTest {
    pub fn new() -> Self {
        Self { gql_schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.gql_schema, "viaduct.api.testschema".to_owned()), execution_context: self.internal_context.execution_context }
    }

    fn mk<T>(&self, map: HashMap<String, Option<KotlinAny>>, gql_type: Option<GraphQLInputObjectType>) -> T {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 64");
        let ctor = cls.java.declared_constructors.todo!("translate CallExpression at Kotlin line 65").todo!("translate CallExpression at Kotlin line 70");
        let resolved_gql_type = gql_type.unwrap_or_else(|| self.gql_schema.schema.get_type_as(todo!("translate PostfixExpression at Kotlin line 74")));
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 75");
    }

    fn one_of_type(&self, name: String, a: String, b: String) -> GraphQLInputObjectType { GraphQLInputObjectType::Builder::new()::name(name)::field(GraphQLInputObjectField::Builder::new()::name(a)::type_(graphql.scalars.graph_ql_string)::build())::field(GraphQLInputObjectField::Builder::new()::name(b)::type_(graphql.scalars.graph_ql_string)::build())::with_directive(graphql.directives.one_of_directive)::build() }

    pub fn one_of_passes_with_exactly_one_field_set(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn one_of_throws_when_no_field_set(&self) {
        let e = todo!("translate CallExpression at Kotlin line 123");
        assert!(todo!("translate PostfixExpression at Kotlin line 126").contains("Exactly one field must be set".to_owned()));
    }

    pub fn one_of_throws_when_more_than_one_field_set(&self) {
        let e = todo!("translate CallExpression at Kotlin line 131");
        assert!(todo!("translate PostfixExpression at Kotlin line 134").contains("Exactly one field must be set".to_owned()));
    }

    pub fn one_of_throws_when_two_keys_supplied_even_if_all_values_are_null(&self) {
        let e = todo!("translate CallExpression at Kotlin line 139");
        assert!(todo!("translate PostfixExpression at Kotlin line 142").contains("Exactly one field must be set".to_owned()));
    }

    pub fn one_of_throws_when_one_non_null_and_one_explicit_null_key_supplied(&self) {
        let e = todo!("translate CallExpression at Kotlin line 149");
        assert!(todo!("translate PostfixExpression at Kotlin line 152").contains("Exactly one field must be set".to_owned()));
    }

    pub fn one_of_throws_when_the_single_supplied_key_has_a_null_value(&self) {
        let e = todo!("translate CallExpression at Kotlin line 157");
        assert!(todo!("translate PostfixExpression at Kotlin line 160").contains("must have a non-null value".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 161").contains("byId".to_owned()));
    }

    pub fn test_init_via_builder_throws_when_missing_non_nullable_fields_without_default_value(&self) {
        todo!("translate CallExpression at Kotlin line 166");
        todo!("translate CallExpression at Kotlin line 169");
    }

    pub fn test_init_via_constructor_can_construct_with_missing_non_nullable_defaulted_fields(&self) {
        let inp = todo!("translate CallExpression at Kotlin line 176");
        assert!(inp.is_present(Input1::fields::enum_field_with_default));
        assert!(inp.is_present(Input1::fields::non_null_enum_field_with_default));
        assert_eq!(E1::a, inp.enum_field_with_default);
        assert_eq!(E1::a, inp.non_null_enum_field_with_default);
    }

    pub fn test_init_via_constructor_throws_when_missing_non_nullable_fields(&self) {
        let err = todo!("translate CallExpression at Kotlin line 189");
        assert!(todo!("translate IsExpression at Kotlin line 192"));
    }

    pub fn test_init_via_constructor_throws_when_missing_non_nullable_fields_are_set_to_explicit_null(&self) {
        let err = todo!("translate CallExpression at Kotlin line 197");
        assert!(todo!("translate IsExpression at Kotlin line 200"));
    }

    pub fn test_init_via_constructor_throws_when_missing_non_nullable_defaulted_fields_are_set_to_explicit_null(&self) {
        let err = todo!("translate CallExpression at Kotlin line 205");
        assert!(todo!("translate IsExpression at Kotlin line 215"));
    }

    pub fn test_init_via_constructor_throws_when_a_non_nullable_field_has_a_null_value(&self) {
        let m = map_of(todo!("translate BinaryExpression at Kotlin line 220"));
        let err = todo!("translate CallExpression at Kotlin line 221");
        assert!(todo!("translate IsExpression at Kotlin line 222"));
    }

    pub fn test_default_values_via_builder(&self) {
        let input = Input1::Builder::new(self.execution_context)::non_null_string_field("test".to_owned())::enum_field_with_default(E1::b)::build();
        assert!(input.is_present(Input1::fields::enum_field_with_default));
        assert_eq!(E1::b, input.enum_field_with_default);
        assert!(input.is_present(Input1::fields::non_null_enum_field_with_default));
        assert_eq!(E1::a, input.non_null_enum_field_with_default);
    }

    pub fn arbitrary_precision_scalar_defaults_accept_supported_literal_forms(&self) {
        let decimal = BigDecimal::new("12345678901234567890.12345678901234567890".to_owned());
        let integer = BigInteger::new("123456789012345678901234567890".to_owned());
        let input_type = GraphQLInputObjectType::Builder::new()::name("ArbitraryPrecisionDefaults".to_owned())::field(GraphQLInputObjectField::Builder::new()::name("decimal".to_owned())::type_(ExtendedScalars::graph_ql_big_decimal)::default_value_literal(StringValue::new(decimal.to_string()))::build())::field(GraphQLInputObjectField::Builder::new()::name("integerFromString".to_owned())::type_(ExtendedScalars::graph_ql_big_integer)::default_value_literal(StringValue::new(format!("{}.0", integer)))::build())::field(GraphQLInputObjectField::Builder::new()::name("integerFromFloat".to_owned())::type_(ExtendedScalars::graph_ql_big_integer)::default_value_literal(FloatValue::new(BigDecimal::new("42.0".to_owned())))::build())::build();
        let input = DefaultValueTestInput::new(input_type);
        assert_eq!(decimal, input.field("decimal".to_owned()));
        assert_eq!(integer, input.field("integerFromString".to_owned()));
        assert_eq!(BigInteger::value_of(42), input.field("integerFromFloat".to_owned()));
    }

    pub fn programmatic_defaults_resolve_nested_inputs_lists_enums_and_temporal_scalars(&self) {
        let enum_type = self.gql_schema.schema.get_type_as("E1".to_owned());
        let input2_type = GraphQLInputObjectType::new_input_object()::name("Input2".to_owned())::field(GraphQLInputObjectField::new_input_object_field()::name("stringField".to_owned())::type_(graphql.scalars.graph_ql_string)::default_value_programmatic("nested".to_owned()))::build();
        let parse_count = AtomicInteger::new();
        let date_time_type = GraphQLScalarType::new_scalar()::name("DateTime".to_owned())::coercing(todo!("translate ObjectLiteralExpression at Kotlin line 290"))::build();
        let instant = Instant::parse("2024-01-15T10:30:00Z".to_owned());
        let input_type = GraphQLInputObjectType::new_input_object()::name("ProgrammaticDefaults".to_owned())::field(GraphQLInputObjectField::new_input_object_field()::name("nested".to_owned())::type_(input2_type)::default_value_programmatic(HashMap::new()))::field(GraphQLInputObjectField::new_input_object_field()::name("enums".to_owned())::type_(GraphQLList::list(enum_type))::default_value_programmatic(vec!["A".to_owned(), "B".to_owned()]))::field(GraphQLInputObjectField::new_input_object_field()::name("dateTime".to_owned())::type_(date_time_type)::default_value_programmatic(instant.to_string()))::field(GraphQLInputObjectField::new_input_object_field()::name("realDateTime".to_owned())::type_(ExtendedScalars::date_time)::default_value_programmatic(instant.to_string()))::field(GraphQLInputObjectField::new_input_object_field()::name("required".to_owned())::type_(GraphQLNonNull::non_null(graphql.scalars.graph_ql_string))::default_value_programmatic("fallback".to_owned()))::build();
        let input = DefaultValueTestInput::new(input_type);
        input.validate();
        assert!(input.is_field_present("nested".to_owned()));
        assert_eq!("nested".to_owned(), input.field("nested".to_owned()).string_field);
        assert_eq!(vec![E1::a, E1::b], input.field("enums".to_owned()));
        assert_eq!(instant, input.field("dateTime".to_owned()));
        assert_eq!(1, parse_count.get());
        assert_eq!(instant, input.field("realDateTime".to_owned()));
        assert_eq!("fallback".to_owned(), input.field("required".to_owned()));
        assert!(input.input_data.is_empty());
        let explicit_null = DefaultValueTestInput::new(input_type, map_of(todo!("translate BinaryExpression at Kotlin line 337"), todo!("translate BinaryExpression at Kotlin line 337")));
        assert!(explicit_null.is_field_present("nested".to_owned()));
        assert_null(explicit_null.field("nested".to_owned()));
        todo!("translate CallExpression at Kotlin line 340");
    }

    pub fn internally_coerced_defaults_bypass_scalar_parsing(&self) {
        let parse_count = AtomicInteger::new();
        let date_time_type = GraphQLScalarType::new_scalar()::name("DateTime".to_owned())::coercing(todo!("translate ObjectLiteralExpression at Kotlin line 347"))::build();
        let instant = Instant::parse("2024-01-15T10:30:00Z".to_owned());
        let value = default_value_to_ir(InputValueWithState::new_internal_value(instant), date_time_type, self.gql_schema);
        assert_eq!(instant, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 361")).instant);
        assert_eq!(0, parse_count.get());
    }

    pub fn synthetic_argument_type_materializes_programmatic_and_literal_defaults(&self) {
        let field = GraphQLFieldDefinition::new_field_definition()::name("field".to_owned())::type_(graphql.scalars.graph_ql_string)::argument(GraphQLArgument::new_argument()::name("programmatic".to_owned())::type_(graphql.scalars.graph_ql_string)::default_value_programmatic("external".to_owned()))::argument(GraphQLArgument::new_argument()::name("literal".to_owned())::type_(graphql.scalars.graph_ql_int)::default_value_literal(IntValue::new(BigInteger::value_of(7))))::build();
        let schema = EngineSchema::new(GraphQLSchema::new_schema()::query(GraphQLObjectType::new_object()::name("Query".to_owned())::field(field))::build());
        let input_type = InputTypeFactory::arguments_input_type("Query_Field_Arguments".to_owned(), "Query".to_owned(), "field".to_owned(), schema);
        let input = DefaultValueTestInput::new(input_type);
        assert!(input.is_field_present("programmatic".to_owned()));
        assert_eq!("external".to_owned(), input.field("programmatic".to_owned()));
        assert_eq!(7, input.field("literal".to_owned()));
        assert_null(DefaultValueTestInput::new(input_type, map_of(todo!("translate BinaryExpression at Kotlin line 387")))::field("programmatic".to_owned()));
    }

    pub fn test_unwrap_values_via_builder(&self) {
        let input = Input1::Builder::new(self.execution_context)::non_null_string_field("test".to_owned())::int_field(1)::input_field(None)::build();
        assert!(input.is_present(Input1::fields::enum_field_with_default));
        assert!(input.is_present(Input1::fields::non_null_enum_field_with_default));
        assert_eq!(E1::a, input.enum_field_with_default);
        assert_eq!(E1::a, input.non_null_enum_field_with_default);
        assert_eq!("test".to_owned(), input.non_null_string_field);
        assert_eq!(1, input.int_field);
        assert_false(input.is_present(Input1::fields::string_field));
        assert_null(input.string_field);
        assert_false(input.is_present(Input1::fields::list_field));
        assert_null(input.list_field);
        assert!(input.is_present(Input1::fields::input_field));
        assert_null(input.input_field);
    }

    pub fn test_to_builder(&self) {
        let input1 = Input1::Builder::new(self.execution_context)::non_null_string_field("test".to_owned())::int_field(1)::input_field(None)::build();
        let input2 = input1.to_builder().string_field("test toBuilder".to_owned()).build();
        assert_false(input1.is_present(Input1::fields::string_field));
        assert!(input2.is_present(Input1::fields::string_field));
        assert_eq!("test toBuilder".to_owned(), input2.string_field);
        assert!(input2.is_present(Input1::fields::int_field));
        assert_eq!(1, input2.int_field);
        assert_eq!("test".to_owned(), input2.non_null_string_field);
        assert!(input2.is_present(Input1::fields::input_field));
        assert_null(input2.input_field);
    }

    pub fn test_init_via_reflection_with_values(&self) {
        let args = map_of(todo!("translate BinaryExpression at Kotlin line 439"), todo!("translate BinaryExpression at Kotlin line 440"), todo!("translate BinaryExpression at Kotlin line 441"), todo!("translate BinaryExpression at Kotlin line 442"), todo!("translate BinaryExpression at Kotlin line 443"));
        let input = mk(args);
        assert_eq!(E1::b, input.enum_field_with_default);
        assert_eq!(E1::b, input.non_null_enum_field_with_default);
        assert_eq!("test".to_owned(), input.non_null_string_field);
        assert!(input.is_present(Input1::fields::string_field));
        assert_eq!("test".to_owned(), input.string_field);
        assert!(input.is_present(Input1::fields::int_field));
        assert_eq!(1, input.int_field);
        assert_false(input.is_present(Input1::fields::list_field));
        assert_null(input.list_field);
        assert_false(input.is_present(Input1::fields::nested_list_field));
        assert_null(input.input_field);
    }

    pub fn test_init_via_reflection_with_raw_values(&self) {
        let args = map_of(todo!("translate BinaryExpression at Kotlin line 466"), todo!("translate BinaryExpression at Kotlin line 467"), todo!("translate BinaryExpression at Kotlin line 468"), todo!("translate BinaryExpression at Kotlin line 469"), todo!("translate BinaryExpression at Kotlin line 470"), todo!("translate BinaryExpression at Kotlin line 471"), todo!("translate BinaryExpression at Kotlin line 472"), todo!("translate BinaryExpression at Kotlin line 473"));
        let input = mk(args);
        assert_eq!(E1::b, input.enum_field_with_default);
        assert_eq!(E1::b, input.non_null_enum_field_with_default);
        assert_eq!("test".to_owned(), input.string_field);
        assert_eq!(1, input.int_field);
        assert_eq!("test".to_owned(), input.non_null_string_field);
        assert_eq!(vec![E1::a], input.list_field);
        assert_eq!(vec![vec![E1::a]], input.nested_list_field);
        assert!(todo!("translate IsExpression at Kotlin line 484"));
        assert_eq!("input2 test".to_owned(), todo!("translate PostfixExpression at Kotlin line 485").string_field);
    }

    pub fn test_arguments_type(&self) {
        let argument_name = todo!("translate PostfixExpression at Kotlin line 490");
        let coord = (todo!("translate BinaryExpression at Kotlin line 491")).gj;
        let arguments = self.gql_schema.schema.get_field_definition(coord).arguments;
        let fields = arguments.todo!("translate CallExpression at Kotlin line 493");
        let input_object = GraphQLInputObjectType::Builder::new()::name(argument_name)::fields(fields)::build();
        let args = map_of(todo!("translate BinaryExpression at Kotlin line 509"), todo!("translate BinaryExpression at Kotlin line 510"));
        let arguments_input = mk(args, input_object);
        assert!(arguments_input.is_present(O2_ArgumentedField_Arguments::fields::string_arg));
        assert!(arguments_input.is_present(O2_ArgumentedField_Arguments::fields::input_arg));
        assert!(arguments_input.is_present(O2_ArgumentedField_Arguments::fields::int_arg_with_default));
        assert_false(arguments_input.is_present(O2_ArgumentedField_Arguments::fields::id_arg));
        assert_eq!("test".to_owned(), arguments_input.string_arg);
        assert_eq!(1, arguments_input.int_arg_with_default);
        assert!(todo!("translate IsExpression at Kotlin line 528"));
        assert_eq!(E1::a, todo!("translate PostfixExpression at Kotlin line 529").enum_field_with_default);
    }

    pub fn test_wrap_is_lazy_and_throw_exception_when_get(&self) {
        let args = map_of(todo!("translate BinaryExpression at Kotlin line 535"), todo!("translate BinaryExpression at Kotlin line 536"), todo!("translate BinaryExpression at Kotlin line 537"), todo!("translate BinaryExpression at Kotlin line 538"));
        let input = mk(args);
        assert_not_null(input);
        todo!("translate CallExpression at Kotlin line 543");
    }

    pub fn test_default_input_value_as_map(&self) {
        let a = Input3::Builder::new(self.execution_context)::build();
        assert!(todo!("translate IsExpression at Kotlin line 549"));
        assert_eq!("defaultStringField".to_owned(), todo!("translate PostfixExpression at Kotlin line 550").string_field);
    }

    pub fn global_id_wrapping(&self) {
        let id = "a".to_owned();
        let id2 = GlobalID::new(O1::reflection, "b".to_owned());
        let id3 = GlobalID::new(O2::reflection, "1".to_owned());
        let ids = vec![vec![None, id3]];
        let input = InputWithGlobalIDs::Builder::new(self.execution_context)::id(id)::id2(id2)::ids(ids)::build();
        assert_eq!(input.id, id);
        assert_eq!(id2.type_.name, input.id2.type_.name);
        assert_eq!(id2.internal_id, input.id2.internal_id);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 571"), todo!("translate BinaryExpression at Kotlin line 572"), todo!("translate BinaryExpression at Kotlin line 573")), input.input_data);
    }

    pub fn global_id_wrapping_nested(&self) {
        let id1 = "a".to_owned();
        let id2 = GlobalID::new(TestUser::reflection, "b".to_owned());
        let inp = Input1::Builder::new(self.execution_context)::non_null_string_field("".to_owned())::input_field(Input2::Builder::new(self.execution_context)::id1(id1)::id2(id2)::build())::build();
        assert_eq!(id1, todo!("translate SafeQualifiedExpression at Kotlin line 595"));
        assert_eq!(id2, todo!("translate SafeQualifiedExpression at Kotlin line 596"));
    }

    pub fn date_time_wrapping(&self) {
        let inp = Input2::Builder::new(self.execution_context)::date_time_field(Instant::max)::build();
        assert_eq!(Instant::max, inp.date_time_field);
    }

    pub fn date_time_wrapping_nested(&self) {
        let inp = Input1::Builder::new(self.execution_context)::non_null_string_field("".to_owned())::input_field(Input2::Builder::new(self.execution_context)::date_time_field(Instant::max)::build())::build();
        assert_eq!(Instant::max, todo!("translate SafeQualifiedExpression at Kotlin line 619"));
    }
}

pub struct InputLikeBaseTest_OneOfTestInput {
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub context: InternalContext,
}

impl InputLikeBaseTest_OneOfTestInput {
    pub fn new(input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { input_data, graph_ql_input_object_type, context: internal_context }
    }

    pub fn validate(&self) -> Inferred { validate_input_data_and_throw_as_framework_error() }
}

pub struct InputLikeBaseTest_DefaultValueTestInput {
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub context: InternalContext,
}

impl InputLikeBaseTest_DefaultValueTestInput {
    pub fn new(graph_ql_input_object_type: GraphQLInputObjectType, input_data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { graph_ql_input_object_type, input_data, context: internal_context }
    }

    pub fn field<T>(&self, name: String) -> T { get(name) }

    pub fn validate(&self) -> Inferred { validate_input_data_and_throw_as_framework_error() }
}
