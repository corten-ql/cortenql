// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/ValueStringConverterTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct ValueStringConverterTest {
    test_schema: String,
    schema: Inferred,
}

impl ValueStringConverterTest {
    pub fn new() -> Self {
        Self { test_schema: todo!("translate StringTemplateExpression at Kotlin line 19").trim_indent(), schema: todo!("derive property at Kotlin line 64") }
    }

    fn assert_round_trip(&self, type_name: String, content_str: String, expected_result: Option<String>) {
        let type_def = self.schema.types[type_name].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 83"));
        let kind_code = todo!("translate WhenExpression at Kotlin line 86");
        let input_encoded_str = todo!("translate StringTemplateExpression at Kotlin line 98");
        let value = ValueStringConverter::string_to_simple_value(input_encoded_str);
        let output_encoded_str = ValueStringConverter::simple_value_to_string(value);
        let expected_content = expected_result.unwrap_or_else(|| content_str);
        let expected_encoded_str = todo!("translate StringTemplateExpression at Kotlin line 108");
        assert_eq!(expected_encoded_str, output_encoded_str);
    }

    pub fn boolean_round_trip(&self, value: String) {
        assert_round_trip("Boolean".to_owned(), value);
    }

    pub fn int_round_trip(&self, value: String) {
        assert_round_trip("Int".to_owned(), value);
    }

    pub fn byte_round_trip(&self, value: String) {
        assert_round_trip("Byte".to_owned(), value);
    }

    pub fn short_round_trip(&self, value: String) {
        assert_round_trip("Short".to_owned(), value);
    }

    pub fn long_positive_from_int_value(&self) {
        let value = ViaductSchema::int_literal::of("9223372036854775807".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 143"), result);
    }

    pub fn long_from_string_value(&self) {
        assert_round_trip("Long".to_owned(), "9223372036854775807".to_owned());
    }

    pub fn long_negative(&self) {
        assert_round_trip("Long".to_owned(), "-9223372036854775808".to_owned());
    }

    pub fn float_round_trip(&self, input: String, expected: String) {
        assert_round_trip("Float".to_owned(), input, expected);
    }

    pub fn string_round_trip(&self, value: String) {
        assert_round_trip("String".to_owned(), value);
    }

    pub fn id_round_trip(&self, value: String) {
        assert_round_trip("ID".to_owned(), value);
    }

    pub fn date_time_scalars_round_trip(&self, type_name: String, value: String) {
        assert_round_trip(type_name, value);
    }

    pub fn json_round_trip(&self, value: String) {
        assert_round_trip("Json".to_owned(), value);
    }

    pub fn enum_round_trip(&self, type_name: String, value: String) {
        assert_round_trip(type_name, value);
    }

    pub fn error_invalid_boolean_value(&self) {
        todo!("translate CallExpression at Kotlin line 244");
    }

    pub fn error_invalid_integer_value(&self) {
        let ki = K_INT_VALUE::to_char();
        todo!("translate CallExpression at Kotlin line 253");
    }

    pub fn error_invalid_float_value(&self) {
        let kf = K_FLOAT_VALUE::to_char();
        todo!("translate CallExpression at Kotlin line 262");
    }

    pub fn error_empty_string(&self) {
        todo!("translate CallExpression at Kotlin line 269");
    }

    pub fn error_string_to_simple_value_with_unknown_kind_code_should_fail(&self) {
        todo!("translate CallExpression at Kotlin line 276");
    }

    pub fn enum_value_encodes_with_kind_code(&self) {
        let value = ViaductSchema::enum_lit::of("VALUE".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 286"), result);
    }

    pub fn error_unsupported_value_type_list_value(&self) {
        let list_value = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("test".to_owned())]);
        todo!("translate CallExpression at Kotlin line 292");
    }

    pub fn error_unsupported_value_type_object_value(&self) {
        let object_value = ViaductSchema::object_literal::of(HashMap::new());
        todo!("translate CallExpression at Kotlin line 300");
    }

    pub fn boolean_value_encodes_with_kind_code(&self) {
        let result = ValueStringConverter::simple_value_to_string(ViaductSchema::true_);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 308"), result);
    }

    pub fn int_value_encodes_with_kind_code(&self) {
        let value = ViaductSchema::int_literal::of("42".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 315"), result);
    }

    pub fn float_value_encodes_with_kind_code(&self) {
        let value = ViaductSchema::float_literal::of("3.14".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 322"), result);
    }

    pub fn string_value_encodes_with_kind_code(&self) {
        let value = ViaductSchema::string_literal::of("true".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 329"), result);
    }

    pub fn boolean_parse_true_explicitly(&self) {
        assert_round_trip("Boolean".to_owned(), "true".to_owned());
    }

    pub fn error_invalid_boolean_string_format(&self) {
        todo!("translate CallExpression at Kotlin line 341");
        todo!("translate CallExpression at Kotlin line 345");
        todo!("translate CallExpression at Kotlin line 349");
        todo!("translate CallExpression at Kotlin line 354");
    }

    pub fn string_kind_code_decodes_to_string_value(&self) {
        let value = ValueStringConverter::string_to_simple_value(todo!("translate StringTemplateExpression at Kotlin line 361"));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 362").java, value.java_class);
        assert_eq!("some-value".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 363")).value);
    }

    pub fn string_value_with_empty_content(&self) {
        let value = ViaductSchema::string_literal::of("".to_owned());
        let result = ValueStringConverter::simple_value_to_string(value);
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 370"), result);
    }

    pub fn boolean_parsing_explicit_true_and_false(&self) {
        let kb = K_BOOLEAN_VALUE::to_char();
        let true_value = ValueStringConverter::string_to_simple_value(format!("{}true", kb));
        assert_eq!(ViaductSchema::true_, true_value);
        let false_value = ValueStringConverter::string_to_simple_value(format!("{}false", kb));
        assert_eq!(ViaductSchema::false_, false_value);
    }

    pub fn compound_default_value_comparison_by_depth(&self) {
        let list1 = ListConstant::new(1, vec!["a".to_owned(), "b".to_owned()]);
        let list2 = ListConstant::new(2, vec!["c".to_owned(), "d".to_owned()]);
        let obj1 = InputObjectConstant::new(1, map_of(todo!("translate BinaryExpression at Kotlin line 387")));
        let obj2 = InputObjectConstant::new(3, map_of(todo!("translate BinaryExpression at Kotlin line 388")));
        assert(list1 < list2);
        assert(list1 < obj2);
        assert(obj1 < obj2);
        assert(list2 < obj2);
    }

    pub fn compound_default_value_key_property_for_list_constant(&self) {
        let elements = vec!["1".to_owned(), "2".to_owned(), "3".to_owned()];
        let list_value = ListConstant::new(1, elements);
        assert_eq!(elements, list_value.key);
    }

    pub fn compound_default_value_key_property_for_input_object_constant(&self) {
        let field_pairs = map_of(todo!("translate BinaryExpression at Kotlin line 405"), todo!("translate BinaryExpression at Kotlin line 405"));
        let obj_value = InputObjectConstant::new(1, field_pairs);
        assert_eq!(field_pairs, obj_value.key);
    }
}
