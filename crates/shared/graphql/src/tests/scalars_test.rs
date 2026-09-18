// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/ScalarsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 33
pub struct ScalarsTest {
    ctx: Inferred,
    locale: Inferred,
    coerced_variables: Inferred,
}

impl ScalarsTest {
    pub fn new() -> Self {
        Self { ctx: GraphQLContext::new_context()::build(), locale: Locale::get_default(), coerced_variables: CoercedVariables::empty_variables() }
    }

    pub fn json_literal_lists_may_contain_null(&self) {
        assert_eq!(vec![BigInteger::one, None], Scalars::json::coercing::parse_literal(Parser::parse_value("[1, null]".to_owned()), self.coerced_variables, self.ctx, self.locale));
    }

    pub fn json_literal_recursion_includes_objects_enums_and_variables(&self) {
        let value = ObjectValue::new_object_value()::object_fields(vec![ObjectField::new("list".to_owned(), Parser::parse_value(todo!("translate StringTemplateExpression at Kotlin line 50"))), ObjectField::new("variable".to_owned(), VariableReference::new_variable_reference()::name("input".to_owned())::build())])::build();
        let variables = CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 54")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 58")), Scalars::json::coercing::parse_literal(value, variables, self.ctx, self.locale));
        let external = map_of(todo!("translate BinaryExpression at Kotlin line 62"));
        assert_eq!(external, Scalars::json::coercing::parse_value(external, self.ctx, self.locale));
        assert_eq!(external, Scalars::json::coercing::serialize(external, self.ctx, self.locale));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 66")), Scalars::json::coercing::parse_literal(Scalars::json::coercing::value_to_literal(external, self.ctx, self.locale), self.coerced_variables, self.ctx, self.locale));
    }

    pub fn json_variables_nested_inside_literal_objects_and_lists_preserve_nulls(&self) {
        let value = Parser::new()::parse_document(todo!("translate StringTemplateExpression at Kotlin line 73"))::get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 74").java)::single()::selection_set::get_selections_of_type(todo!("translate ClassLiteralExpression at Kotlin line 75").java)::single()::arguments::single()::value;
        let variables = CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 76"), todo!("translate BinaryExpression at Kotlin line 76")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 79")), Scalars::json::coercing::parse_literal(value, variables, self.ctx, self.locale));
    }
}

pub struct ScalarsTest_DateTimeScalarTest {
    coercing: Inferred,
}

impl ScalarsTest_DateTimeScalarTest {
    pub fn new() -> Self {
        Self { coercing: Scalars::date_time_scalar::coercing }
    }

    pub fn serialize_with_instant_converts_to_offset_date_time_format(&self) {
        let instant = Instant::parse("2023-06-15T10:30:00Z".to_owned());
        let result = self.coercing.serialize(instant, ctx, locale);
        assert_not_null(result);
    }

    pub fn serialize_with_offset_date_time_delegates_to_extended_scalars(&self) {
        let offset_date_time = OffsetDateTime::of(2023, 6, 15, 10, 30, 0, 0, ZoneOffset::utc);
        let result = self.coercing.serialize(offset_date_time, ctx, locale);
        assert_not_null(result);
    }

    pub fn serialize_with_string_delegates_to_extended_scalars(&self) {
        let date_time_string = "2023-06-15T10:30:00Z".to_owned();
        let result = self.coercing.serialize(date_time_string, ctx, locale);
        assert_not_null(result);
    }

    pub fn parse_value_with_instant_converts_to_offset_date_time_format(&self) {
        let instant = Instant::parse("2023-06-15T10:30:00Z".to_owned());
        let result = self.coercing.parse_value(instant, ctx, locale);
        assert_not_null(result);
    }

    pub fn parse_value_with_offset_date_time_delegates_to_extended_scalars(&self) {
        let offset_date_time = OffsetDateTime::of(2023, 6, 15, 10, 30, 0, 0, ZoneOffset::utc);
        let result = self.coercing.parse_value(offset_date_time, ctx, locale);
        assert_not_null(result);
    }

    pub fn parse_value_with_string_delegates_to_extended_scalars(&self) {
        let date_time_string = "2023-06-15T10:30:00Z".to_owned();
        let result = self.coercing.parse_value(date_time_string, ctx, locale);
        assert_not_null(result);
    }

    pub fn parse_literal_delegates_to_extended_scalars(&self) {
        let string_value = StringValue::new_string_value("2023-06-15T10:30:00Z".to_owned())::build();
        let result = self.coercing.parse_literal(string_value, coerced_variables, ctx, locale);
        assert_not_null(result);
    }

    pub fn value_to_literal_with_offset_date_time_returns_string_value(&self) {
        let offset_date_time = OffsetDateTime::of(2023, 6, 15, 10, 30, 0, 0, ZoneOffset::utc);
        let result = self.coercing.value_to_literal(offset_date_time, ctx, locale);
        assert!(todo!("translate IsExpression at Kotlin line 141"));
        assert_not_null((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 142")).value);
    }

    pub fn value_to_literal_with_instant_returns_string_value(&self) {
        let instant = Instant::parse("2023-06-15T10:30:00Z".to_owned());
        let result = self.coercing.value_to_literal(instant, ctx, locale);
        assert!(todo!("translate IsExpression at Kotlin line 149"));
        assert_not_null((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 150")).value);
    }

    pub fn value_to_literal_with_null_ctx_and_locale_does_not_throw(&self) {
        let offset_date_time = OffsetDateTime::of(2023, 6, 15, 10, 30, 0, 0, ZoneOffset::utc);
        let result = self.coercing.value_to_literal(offset_date_time, None, None);
        assert!(todo!("translate IsExpression at Kotlin line 159"));
        assert_not_null((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 160")).value);
    }

    pub fn scalar_has_correct_name(&self) {
        assert_eq!(ExtendedScalars::date_time::name, Scalars::date_time_scalar::name);
    }
}

pub struct ScalarsTest_GraphQLLongTest {
    coercing: Inferred,
    valid_inputs: Inferred,
    invalid_inputs: Vec<KotlinAny>,
}

impl ScalarsTest_GraphQLLongTest {
    pub fn new() -> Self {
        Self { coercing: Scalars::graph_ql_long::coercing, valid_inputs: vec![todo!("translate BinaryExpression at Kotlin line 174"), todo!("translate BinaryExpression at Kotlin line 175"), todo!("translate BinaryExpression at Kotlin line 176"), todo!("translate BinaryExpression at Kotlin line 177"), todo!("translate BinaryExpression at Kotlin line 178"), todo!("translate BinaryExpression at Kotlin line 179"), todo!("translate BinaryExpression at Kotlin line 180"), todo!("translate BinaryExpression at Kotlin line 181"), todo!("translate BinaryExpression at Kotlin line 182"), todo!("translate BinaryExpression at Kotlin line 183"), todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185"), todo!("translate BinaryExpression at Kotlin line 186"), todo!("translate BinaryExpression at Kotlin line 187"), todo!("translate BinaryExpression at Kotlin line 188")], invalid_inputs: vec!["".to_owned(), "not a number ".to_owned(), "42.3".to_owned(), 42.3, 42.3f, BigInteger::value_of(Long::max_value)::add(BigInteger::one), BigInteger::value_of(Long::min_value)::subtract(BigInteger::one), Any::new()] }
    }

    pub fn scalar_has_correct_name(&self) {
        assert_eq!("Long".to_owned(), Scalars::graph_ql_long::name);
    }

    pub fn scalar_has_correct_description(&self) {
        let description = Scalars::graph_ql_long::description;
        assert_not_null(description);
        assert!(todo!("translate PostfixExpression at Kotlin line 457").contains("Long".to_owned()));
        assert!(description.contains("string".to_owned()));
    }
}

pub struct ScalarsTest_GraphQLLongTest_SerializeTest {

}

impl ScalarsTest_GraphQLLongTest_SerializeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn serialize_long_returns_string_representation(&self) {
        let result = coercing.serialize(12345i64, ctx, locale);
        assert_eq!("12345".to_owned(), result);
    }

    pub fn serialize_int_returns_string_representation(&self) {
        let result = coercing.serialize(12345, ctx, locale);
        assert_eq!("12345".to_owned(), result);
    }

    pub fn serialize_string_number_returns_string_representation(&self) {
        let result = coercing.serialize("12345".to_owned(), ctx, locale);
        assert_eq!("12345".to_owned(), result);
    }

    pub fn serialize_double_returns_string_representation(&self) {
        let result = coercing.serialize(12345.0, ctx, locale);
        assert_eq!("12345".to_owned(), result);
    }

    pub fn serialize_invalid_type_throws_coercing_serialize_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 230");
        assert!(todo!("translate PostfixExpression at Kotlin line 233").contains("Expected type 'Long'".to_owned()));
    }

    pub fn serialize_non_numeric_string_throws_coercing_serialize_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 238");
        assert!(todo!("translate PostfixExpression at Kotlin line 241").contains("Expected type 'Long'".to_owned()));
    }

    pub fn serialize_decimal_with_fractional_part_throws_coercing_serialize_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 246");
        assert!(todo!("translate PostfixExpression at Kotlin line 249").contains("Expected type 'Long'".to_owned()));
    }

    pub fn serialize_supported_long_values_to_strings(&self) {
        valid_inputs.todo!("translate CallExpression at Kotlin line 254");
    }

    pub fn serialize_rejects_unsupported_long_values(&self) {
        invalid_inputs.todo!("translate CallExpression at Kotlin line 261");
    }
}

pub struct ScalarsTest_GraphQLLongTest_ParseValueTest {

}

impl ScalarsTest_GraphQLLongTest_ParseValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse_value_long_returns_same_value(&self) {
        let result = coercing.parse_value(12345i64, ctx, locale);
        assert_eq!(12345i64, result);
    }

    pub fn parse_value_int_returns_long(&self) {
        let result = coercing.parse_value(12345, ctx, locale);
        assert_eq!(12345i64, result);
    }

    pub fn parse_value_string_returns_long(&self) {
        let result = coercing.parse_value("12345".to_owned(), ctx, locale);
        assert_eq!(12345i64, result);
    }

    pub fn parse_value_invalid_type_throws_coercing_parse_value_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 292");
        assert!(todo!("translate PostfixExpression at Kotlin line 295").contains("Expected type 'Long'".to_owned()));
    }

    pub fn parse_value_non_numeric_string_throws_coercing_parse_value_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 300");
        assert!(todo!("translate PostfixExpression at Kotlin line 303").contains("Expected type 'Long'".to_owned()));
    }

    pub fn parse_value_supports_standard_long_values(&self) {
        valid_inputs.todo!("translate CallExpression at Kotlin line 308");
    }

    pub fn parse_value_rejects_unsupported_long_values(&self) {
        invalid_inputs.todo!("translate CallExpression at Kotlin line 315");
    }
}

pub struct ScalarsTest_GraphQLLongTest_ParseLiteralTest {

}

impl ScalarsTest_GraphQLLongTest_ParseLiteralTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse_literal_string_value_returns_long(&self) {
        let string_value = StringValue::new_string_value("12345".to_owned())::build();
        let result = coercing.parse_literal(string_value, coerced_variables, ctx, locale);
        assert_eq!(12345i64, result);
    }

    pub fn parse_literal_negative_string_value_returns_long(&self) {
        let string_value = StringValue::new_string_value("-1".to_owned())::build();
        let result = coercing.parse_literal(string_value, coerced_variables, ctx, locale);
        assert_eq!(-1i64, result);
    }

    pub fn parse_literal_int_value_returns_long(&self) {
        let int_value = IntValue::new_int_value(BigInteger::value_of(12345))::build();
        let result = coercing.parse_literal(int_value, coerced_variables, ctx, locale);
        assert_eq!(12345i64, result);
    }

    pub fn parse_literal_int_value_at_long_max_value_returns_correct_value(&self) {
        let int_value = IntValue::new_int_value(BigInteger::value_of(Long::max_value))::build();
        let result = coercing.parse_literal(int_value, coerced_variables, ctx, locale);
        assert_eq!(Long::max_value, result);
    }

    pub fn parse_literal_int_value_at_long_min_value_returns_correct_value(&self) {
        let int_value = IntValue::new_int_value(BigInteger::value_of(Long::min_value))::build();
        let result = coercing.parse_literal(int_value, coerced_variables, ctx, locale);
        assert_eq!(Long::min_value, result);
    }

    pub fn parse_literal_int_value_exceeding_long_max_value_throws_exception(&self) {
        let big_value = BigInteger::value_of(Long::max_value)::add(BigInteger::one);
        let int_value = IntValue::new_int_value(big_value)::build();
        let exception = todo!("translate CallExpression at Kotlin line 365");
        assert!(todo!("translate PostfixExpression at Kotlin line 368").contains("Expected value to be in the Long range".to_owned()));
    }

    pub fn parse_literal_int_value_below_long_min_value_throws_exception(&self) {
        let small_value = BigInteger::value_of(Long::min_value)::subtract(BigInteger::one);
        let int_value = IntValue::new_int_value(small_value)::build();
        let exception = todo!("translate CallExpression at Kotlin line 375");
        assert!(todo!("translate PostfixExpression at Kotlin line 378").contains("Expected value to be in the Long range".to_owned()));
    }

    pub fn parse_literal_invalid_string_value_throws_exception(&self) {
        let string_value = StringValue::new_string_value("not-a-number".to_owned())::build();
        let exception = todo!("translate CallExpression at Kotlin line 384");
        assert!(todo!("translate PostfixExpression at Kotlin line 387").contains("Expected value to be a Long".to_owned()));
    }

    pub fn parse_literal_float_value_throws_exception(&self) {
        let float_value = FloatValue::new_float_value(BigDecimal::new("42.3".to_owned()))::build();
        let exception = todo!("translate CallExpression at Kotlin line 393");
        assert!(todo!("translate PostfixExpression at Kotlin line 396").contains("Expected AST type 'IntValue' or 'StringValue'".to_owned()));
    }

    pub fn parse_literal_unsupported_type_throws_exception(&self) {
        let bool_value = BooleanValue::new_boolean_value(true)::build();
        let exception = todo!("translate CallExpression at Kotlin line 402");
        assert!(todo!("translate PostfixExpression at Kotlin line 405").contains("Expected AST type 'IntValue' or 'StringValue'".to_owned()));
    }
}

pub struct ScalarsTest_GraphQLLongTest_ValueToLiteralTest {

}

impl ScalarsTest_GraphQLLongTest_ValueToLiteralTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn value_to_literal_returns_int_value(&self) {
        let result = coercing.value_to_literal(Long::min_value, ctx, locale);
        assert!(todo!("translate IsExpression at Kotlin line 415"));
        assert_eq!(BigInteger::value_of(Long::min_value), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 416")).value);
    }

    pub fn value_to_literal_accepts_values_supported_by_serialize(&self) {
        valid_inputs.todo!("translate CallExpression at Kotlin line 421");
    }

    pub fn value_to_literal_accepts_null_context_and_locale(&self) {
        let result = coercing.value_to_literal(Long::max_value, None, None);
        assert!(todo!("translate IsExpression at Kotlin line 433"));
        assert_eq!(BigInteger::value_of(Long::max_value), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 434")).value);
    }

    pub fn value_to_literal_rejects_invalid_values(&self) {
        invalid_inputs.todo!("translate CallExpression at Kotlin line 439");
    }
}

pub struct ScalarsTest_BackingDataTest {
    coercing: Inferred,
}

impl ScalarsTest_BackingDataTest {
    pub fn new() -> Self {
        Self { coercing: Scalars::backing_data::coercing }
    }

    pub fn serialize_throws_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 468");
        assert!(todo!("translate PostfixExpression at Kotlin line 471").contains("serialize should not be called for BackingData scalar type".to_owned()));
    }

    pub fn parse_value_throws_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 476");
        assert!(todo!("translate PostfixExpression at Kotlin line 479").contains("parseValue should not be called for BackingData scalar type".to_owned()));
    }

    pub fn parse_literal_throws_exception(&self) {
        let string_value = StringValue::new_string_value("any".to_owned())::build();
        let exception = todo!("translate CallExpression at Kotlin line 485");
        assert!(todo!("translate PostfixExpression at Kotlin line 488").contains("parseLiteral should not be called for BackingData scalar type".to_owned()));
    }

    pub fn scalar_has_correct_name(&self) {
        assert_eq!("BackingData".to_owned(), Scalars::backing_data::name);
    }
}

pub struct ScalarsTest_ViaductStandardScalarsTest {

}

impl ScalarsTest_ViaductStandardScalarsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn contains_expected_scalars(&self) {
        let scalars = Scalars::viaduct_standard_scalars;
        assert!(scalars.contains(ExtendedScalars::date));
        assert!(scalars.contains(ExtendedScalars::graph_ql_big_decimal));
        assert!(scalars.contains(ExtendedScalars::graph_ql_big_integer));
        assert!(scalars.contains(ExtendedScalars::graph_ql_byte));
        assert!(scalars.contains(ExtendedScalars::graph_ql_short));
        assert!(scalars.contains(Scalars::json));
        assert!(scalars.contains(ExtendedScalars::time));
        assert!(scalars.contains(Scalars::backing_data));
        assert!(scalars.contains(Scalars::date_time_scalar));
        assert!(scalars.contains(Scalars::graph_ql_long));
    }

    pub fn has_correct_size(&self) {
        assert_eq!(10, Scalars::viaduct_standard_scalars.len());
    }
}
