// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/DecodingErrorHandlingTest.kt
use std::collections::{HashMap, HashSet};
use crate::invalid_schema_exception::InvalidSchemaException;
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 14
pub struct DecodingErrorHandlingTest {
    schema: Inferred,
}

impl DecodingErrorHandlingTest {
    pub fn new() -> Self {
        Self { schema: SchemaWithData::new() }
    }

    pub fn applied_directive_on_type_references_non_existent_directive(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "MyObject".to_owned());
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("nonExistent".to_owned()), HashMap::new());
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 45"), true, vec![applied_directive], vec![], None);
        obj.populate(vec![ext], vec![]);
        todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn applied_directive_on_field_references_non_existent_directive(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "Query".to_owned());
        let string_type = SchemaWithData::Scalar::new(self.schema, "String".to_owned());
        let string_ext = ViaductSchema::extension::of(string_type, todo!("translate LambdaExpression at Kotlin line 64"), true, vec![], None);
        string_type.populate(vec![string_ext]);
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("missingDirective".to_owned()), HashMap::new());
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 76"), true, vec![], vec![], None);
        obj.populate(vec![ext], vec![]);
        todo!("translate CallExpression at Kotlin line 95");
    }

    pub fn applied_directive_on_scalar_references_non_existent_directive(&self) {
        let scalar = SchemaWithData::Scalar::new(self.schema, "MyScalar".to_owned());
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("nonExistent".to_owned()), HashMap::new());
        let extension = ViaductSchema::extension::of(scalar, todo!("translate LambdaExpression at Kotlin line 107"), true, vec![applied_directive], None);
        scalar.populate(vec![extension]);
        todo!("translate CallExpression at Kotlin line 114");
    }

    pub fn applied_directive_on_enum_value_references_non_existent_directive(&self) {
        let enum_type = SchemaWithData::Enum::new(self.schema, "Status".to_owned());
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("nonExistent".to_owned()), HashMap::new());
        let ext = ViaductSchema::extension::of(enum_type, todo!("translate LambdaExpression at Kotlin line 127"), true, vec![], None);
        enum_type.populate(vec![ext]);
        todo!("translate CallExpression at Kotlin line 142");
    }

    pub fn interface_possible_object_types_contains_non_object_type(&self) {
        let iface = SchemaWithData::Interface::new(self.schema, "MyInterface".to_owned());
        let scalar = SchemaWithData::Scalar::new(self.schema, "NotAnObject".to_owned());
        let string_type = SchemaWithData::Scalar::new(self.schema, "String".to_owned());
        let ext = ViaductSchema::extension_with_supers::of(iface, todo!("translate LambdaExpression at Kotlin line 160"), true, vec![], vec![], None);
        todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn object_implements_non_interface_type(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "MyObject".to_owned());
        let scalar = SchemaWithData::Scalar::new(self.schema, "NotAnInterface".to_owned());
        let string_type = SchemaWithData::Scalar::new(self.schema, "String".to_owned());
        todo!("translate CallExpression at Kotlin line 187");
    }

    pub fn union_contains_non_object_member(&self) {
        let union = SchemaWithData::Union::new(self.schema, "MyUnion".to_owned());
        let scalar = SchemaWithData::Scalar::new(self.schema, "NotAnObject".to_owned());
        todo!("translate CallExpression at Kotlin line 219");
    }

    pub fn applied_directive_has_argument_not_defined_in_directive_definition(&self) {
        let directive = SchemaWithData::Directive::new(self.schema, "myDirective".to_owned());
        directive.populate(false, set_of(ViaductSchema::directive::location::field_definition), None, vec![]);
        let directives = map_of(todo!("translate BinaryExpression at Kotlin line 251"));
        let obj = SchemaWithData::Object::new(self.schema, "Query".to_owned());
        let string_type = SchemaWithData::Scalar::new(self.schema, "String".to_owned());
        let string_ext = ViaductSchema::extension::of(string_type, todo!("translate LambdaExpression at Kotlin line 257"), true, vec![], None);
        string_type.populate(vec![string_ext]);
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("myDirective".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 267")));
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 272"), true, vec![], vec![], None);
        obj.populate(vec![ext], vec![]);
        todo!("translate CallExpression at Kotlin line 291");
    }

    pub fn invalid_magic_number_throws_invalid_file_format_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 334");
        assert_message_contains("Invalid magic number".to_owned(), exception);
    }

    pub fn unsupported_file_version_throws_invalid_file_format_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 342");
        assert_message_contains("Unsupported version".to_owned(), exception);
    }

    pub fn max_identifier_length_exceeded_throws_invalid_file_format_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 350");
        assert_message_contains("Max identifier length".to_owned(), exception);
    }

    pub fn reading_beyond_eof_throws_invalid_file_format_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(1, 2, 3));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 100);
        stream.read();
        stream.read();
        stream.read();
        let exception = todo!("translate CallExpression at Kotlin line 367");
        assert_message_contains("Reached EOF".to_owned(), exception);
    }

    pub fn invalid_kind_code_in_definition_stubs_section_throws_invalid_file_format_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(MAGIC_NUMBER);
        out.write_int(FILE_VERSION);
        out.write_int(100);
        out.write_int(1);
        out.write_int(13);
        out.write_int(1);
        out.write_int(1);
        out.write_int(4);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(1);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(MAGIC_IDENTIFIERS);
        todo!("translate ForExpression at Kotlin line 402");
        out.write(0);
        out.pad();
        out.write_int(MAGIC_DEFINITION_STUBS);
        out.write_int(todo!("translate BinaryExpression at Kotlin line 412"));
        out.close();
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 417");
        assert_message_contains("Invalid kind code".to_owned(), exception);
    }

    pub fn invalid_definition_stubs_section_magic_throws_invalid_file_format_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(MAGIC_NUMBER);
        out.write_int(FILE_VERSION);
        out.write_int(100);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(1);
        out.write_int(4);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(MAGIC_IDENTIFIERS);
        out.pad();
        out.write_int(0xBAD5708B.to_int());
        out.close();
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 458");
        assert_message_contains("definition stubs".to_owned(), exception);
    }

    pub fn invalid_source_locations_section_magic_throws_invalid_file_format_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(MAGIC_NUMBER);
        out.write_int(FILE_VERSION);
        out.write_int(100);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(1);
        out.write_int(4);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(MAGIC_IDENTIFIERS);
        out.pad();
        out.write_int(MAGIC_DEFINITION_STUBS);
        out.write_int(0xBADBAD00.to_int());
        out.close();
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 502");
        assert_message_contains("Invalid source locations section magic".to_owned(), exception);
    }

    pub fn invalid_type_expressions_section_magic_throws_invalid_file_format_exception(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(MAGIC_NUMBER);
        out.write_int(FILE_VERSION);
        out.write_int(100);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(1);
        out.write_int(4);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(0);
        out.write_int(MAGIC_IDENTIFIERS);
        out.pad();
        out.write_int(MAGIC_DEFINITION_STUBS);
        out.write_int(MAGIC_SOURCE_LOCATIONS);
        out.write(0);
        out.pad();
        out.write_int(MAGIC_SIMPLE_CONSTANTS);
        out.pad();
        out.write_int(MAGIC_COMPOUND_CONSTANTS);
        out.write_int(0xBADC0DE);
        out.close();
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 558");
        assert_message_contains("Invalid type expressions section magic".to_owned(), exception);
    }

    pub fn definition_not_found_during_decode_throws_invalid_file_format_exception(&self) {
        let types = HashMap::new();
        let identifiers = vec!["UnknownType".to_owned()];
        let exception = todo!("translate CallExpression at Kotlin line 574");
        assert_message_contains("Type not found".to_owned(), exception);
    }

    pub fn type_reference_to_wrong_kind_throws_invalid_file_format_exception(&self) {
        let scalar = SchemaWithData::Scalar::new(self.schema, "MyScalar".to_owned());
        let types = map_of(todo!("translate BinaryExpression at Kotlin line 586"));
        let exception = todo!("translate CallExpression at Kotlin line 589");
        assert_message_contains("Expected Object type".to_owned(), exception);
    }

    pub fn enum_with_empty_extensions_throws_illegal_argument_exception(&self) {
        let enum_type = SchemaWithData::Enum::new(self.schema, "Status".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 610");
        assert_message_contains("Types must have at least one extension".to_owned(), exception);
    }

    pub fn union_with_empty_extensions_throws_illegal_argument_exception(&self) {
        let union_type = SchemaWithData::Union::new(self.schema, "Result".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 620");
        assert_message_contains("Types must have at least one extension".to_owned(), exception);
    }

    pub fn input_with_empty_extensions_throws_illegal_argument_exception(&self) {
        let input_type = SchemaWithData::Input::new(self.schema, "InputData".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 630");
        assert_message_contains("Types must have at least one extension".to_owned(), exception);
    }

    pub fn interface_with_empty_extensions_throws_illegal_argument_exception(&self) {
        let interface_type = SchemaWithData::Interface::new(self.schema, "Node".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 640");
        assert_message_contains("Types must have at least one extension".to_owned(), exception);
    }

    pub fn object_with_empty_extensions_throws_illegal_argument_exception(&self) {
        let object_type = SchemaWithData::Object::new(self.schema, "User".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 650");
        assert_message_contains("Types must have at least one extension".to_owned(), exception);
    }

    pub fn valid_applied_directive_passes_validation(&self) {
        let directive = SchemaWithData::Directive::new(self.schema, "myDirective".to_owned());
        directive.populate(false, set_of(ViaductSchema::directive::location::field_definition), None, vec![]);
        let directives = map_of(todo!("translate BinaryExpression at Kotlin line 670"));
        let obj = SchemaWithData::Object::new(self.schema, "Query".to_owned());
        let string_type = SchemaWithData::Scalar::new(self.schema, "String".to_owned());
        let string_ext = ViaductSchema::extension::of(string_type, todo!("translate LambdaExpression at Kotlin line 676"), true, vec![], None);
        string_type.populate(vec![string_ext]);
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive("myDirective".to_owned()), HashMap::new());
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 687"), true, vec![], vec![], None);
        obj.populate(vec![ext], vec![]);
        directives.validate_applied_directives(obj);
    }

    fn mock_directive(&self, name: String) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 712") }

    pub fn skip_path_validates_descriptions_section_magic_number(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(MAGIC_NUMBER);
        out.write_int(FILE_VERSION);
        out.write_int(100);
        out.write_int(0);
        out.write_int(4);
        out.write_int(0);
        out.write_int(1);
        out.write_int(6);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(0);
        out.write_int(2);
        out.write_int(12);
        out.write_int(MAGIC_IDENTIFIERS);
        out.write_int(MAGIC_DEFINITION_STUBS);
        out.write_int(MAGIC_SOURCE_LOCATIONS);
        out.write(0);
        out.pad();
        out.write_int(0xDEADBEEF.to_int());
        out.write(0);
        todo!("translate ForExpression at Kotlin line 769");
        out.write(0);
        out.pad();
        out.close();
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let exception = todo!("translate CallExpression at Kotlin line 778");
        assert_message_contains("descriptions".to_owned(), exception);
    }

    pub fn out_of_range_description_index_throws_instead_of_returning_null(&self) {
        let decoder = DescriptionsDecoder::for_testing(vec![None, "only one".to_owned()]);
        assert(decoder.get(0) == None);
        assert(decoder.get(1) == "only one".to_owned());
        todo!("translate CallExpression at Kotlin line 795");
    }
}

pub struct DecodingErrorHandlingTest_Companion {
    empty_directives: Inferred,
}

impl DecodingErrorHandlingTest_Companion {
    pub fn new() -> Self {
        Self { empty_directives: HashMap::new() }
    }

    pub fn assert_message_contains(&self, expected_contents: String, exception: KotlinError) {
        let m = todo!("translate PostfixExpression at Kotlin line 309");
        todo!("translate CallExpression at Kotlin line 310");
    }

    pub fn make_header_stream(&self, words: i32) -> InputStream {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        let mut words_left = HEADER_SIZE_IN_WORDS;
        todo!("translate ForExpression at Kotlin line 321");
        todo!("translate CallExpression at Kotlin line 325");
        todo!("translate CallExpression at Kotlin line 326");
        out.close();
        return ByteArrayInputStream::new(baos.to_byte_array());
    }
}
