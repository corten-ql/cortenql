// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/BInputStreamTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct BInputStreamTest {

}

impl BInputStreamTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn read_identifier_handles_strings_at_buffer_boundary(&self) {
        let long_id = "x".to_owned().repeat(100);
        let baos = ByteArrayOutputStream::new();
        baos.write(long_id.to_byte_array(StandardCharsets::us_ascii));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_identifier();
        assert_eq!(long_id, result);
    }

    pub fn read_utf8_string_handles_strings_at_buffer_boundary(&self) {
        let long_string = "x".to_owned().repeat(100);
        let baos = ByteArrayOutputStream::new();
        baos.write(long_string.to_byte_array(StandardCharsets::utf_8));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_utf8_string();
        assert_eq!(long_string, result);
    }

    pub fn read_identifier_handles_very_short_strings(&self) {
        let short_id = "x".to_owned();
        let baos = ByteArrayOutputStream::new();
        baos.write(short_id.to_byte_array(StandardCharsets::us_ascii));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_identifier();
        assert_eq!(short_id, result);
    }

    pub fn read_utf8_string_handles_empty_strings(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_utf8_string();
        assert_eq!("".to_owned(), result);
    }

    pub fn read_utf8_string_handles_utf_8_multibyte_characters(&self) {
        let utf8_string = "hello\u00E9\u4E2D\u6587".to_owned();
        let baos = ByteArrayOutputStream::new();
        baos.write(utf8_string.to_byte_array(StandardCharsets::utf_8));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_utf8_string();
        assert_eq!(utf8_string, result);
    }

    pub fn skip_padding_aligns_to_4_byte_boundary(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(1, 2, 3));
        baos.write(0);
        baos.write(byte_array_of(5, 6, 7, 8));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        stream.read();
        stream.read();
        stream.read();
        stream.skip_padding();
        let next_byte = stream.read();
        assert_eq!(5, next_byte);
    }

    pub fn skip_padding_does_nothing_when_already_aligned(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(1, 2, 3, 4));
        baos.write(byte_array_of(5, 6, 7, 8));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        stream.read();
        stream.read();
        stream.read();
        stream.read();
        stream.skip_padding();
        let next_byte = stream.read();
        assert_eq!(5, next_byte);
    }

    pub fn read_int_reads_little_endian_integer_correctly(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(0x04, 0x03, 0x02, 0x01));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_int();
        assert_eq!(0x01020304, result);
    }

    pub fn read_long_reads_little_endian_long_correctly(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write(byte_array_of(0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01));
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 200);
        let result = stream.read_long();
        assert_eq!(0x0102030405060708i64, result);
    }

    pub fn read_identifier_off_by_one_bug_with_exactly_11_bytes_remaining(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write("abcd".to_owned().to_byte_array(StandardCharsets::us_ascii));
        baos.write(0);
        baos.write("0123456789".to_owned().to_byte_array(StandardCharsets::us_ascii));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 12, 16);
        let first = stream.read_identifier();
        assert_eq!("abcd".to_owned(), first);
        let second = stream.read_identifier();
        assert_eq!("0123456789".to_owned(), second);
    }

    pub fn read_utf8_string_off_by_one_bug_with_exactly_21_bytes_remaining(&self) {
        let baos = ByteArrayOutputStream::new();
        baos.write("abcd".to_owned().to_byte_array(StandardCharsets::utf_8));
        baos.write(0);
        baos.write("01234567890123456789".to_owned().to_byte_array(StandardCharsets::utf_8));
        baos.write(0);
        let input = ByteArrayInputStream::new(baos.to_byte_array());
        let stream = BInputStream::new(input, 22, 26);
        let first = stream.read_utf8_string();
        assert_eq!("abcd".to_owned(), first);
        let second = stream.read_utf8_string();
        assert_eq!("01234567890123456789".to_owned(), second);
    }
}
