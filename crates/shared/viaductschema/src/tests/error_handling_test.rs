// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/ErrorHandlingTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 14
pub struct ErrorHandlingTest {

}

impl ErrorHandlingTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn type_expression_with_excessive_list_depth_throws_exception_during_encoding(&self) {
        let deeply_nested = "[".to_owned().repeat(28) + "Int".to_owned() + "]".to_owned().repeat(28);
        let sdl = format!("type Query { field: {} }", deeply_nested);
        let tdr = SchemaParser::new()::parse(format!("{}\n{}", builtins, sdl));
        let schema = ViaductSchema::from_type_definition_registry(tdr);
        let baos = ByteArrayOutputStream::new();
        let exception = todo!("translate CallExpression at Kotlin line 49");
        assert_message_contains("Max list depth exceeded".to_owned(), exception);
    }

    pub fn b_input_stream_constructor_with_negative_max_string_length_throws_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(1, 2, 3, 4));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 65");
        assert_message_contains("maxStringLength must be at least".to_owned(), exception);
    }

    pub fn b_input_stream_constructor_with_excessive_max_string_length_throws_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(1, 2, 3, 4));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 77");
        assert_message_contains("maxStringLength may not be larger than".to_owned(), exception);
    }

    pub fn accessing_default_value_when_has_default_is_false_throws_exception_for_field_argument(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 89").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 95");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 104");
        let field = query_type.fields.todo!("translate CallExpression at Kotlin line 105");
        let arg = field.args.first();
        assert_eq!(false, arg.has_default);
        todo!("translate CallExpression at Kotlin line 109");
    }

    pub fn accessing_default_value_when_has_default_is_false_throws_exception_for_directive_argument(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 116").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 124");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let directive = todo!("translate PostfixExpression at Kotlin line 133");
        let arg = directive.args.first();
        assert_eq!(false, arg.has_default);
        todo!("translate CallExpression at Kotlin line 137");
    }

    pub fn accessing_default_value_when_has_default_is_false_throws_exception_for_input_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 144").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 153");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let input_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 162");
        let field = input_type.fields.todo!("translate CallExpression at Kotlin line 163");
        assert_eq!(false, field.has_default);
        todo!("translate CallExpression at Kotlin line 166");
    }
}

pub struct ErrorHandlingTest_Companion {

}

impl ErrorHandlingTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn assert_message_contains(&self, expected_contents: String, exception: KotlinError) {
        todo!("translate PostfixExpression at Kotlin line 29").todo!("translate CallExpression at Kotlin line 29");
    }
}
