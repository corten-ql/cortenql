// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/BOutputStreamTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct BOutputStreamTest {

}

impl BOutputStreamTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn large_write_triggers_buffer_flush(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        todo!("translate CallExpression at Kotlin line 23");
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        todo!("translate CallExpression at Kotlin line 31");
    }

    pub fn b_output_stream_offset_tracks_written_bytes(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        assert_eq!(0, out.offset);
        out.write_int(42);
        assert_eq!(4, out.offset);
        out.write_int(43);
        assert_eq!(8, out.offset);
        out.write(0xFF);
        assert_eq!(9, out.offset);
    }

    pub fn write_long_writes_8_bytes(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_long(123456789i64);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(123456789i64, input.read_long());
    }

    pub fn write_long_handles_large_values(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        let large_value = 9223372036854775807i64;
        out.write_long(large_value);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(large_value, input.read_long());
    }

    pub fn write_long_handles_negative_values(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        let negative_value = -123456789i64;
        out.write_long(negative_value);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(negative_value, input.read_long());
    }

    pub fn write_single_byte_works_correctly(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write(0x42);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(0x42, input.read());
    }

    pub fn write_multiple_single_bytes(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write(0x01);
        out.write(0x02);
        out.write(0x03);
        out.write(0xFF);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(0x01, input.read());
        assert_eq!(0x02, input.read());
        assert_eq!(0x03, input.read());
        assert_eq!(0xFF, input.read());
    }

    pub fn mixed_write_operations_maintain_correct_order(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write(0x01);
        out.write_int(42);
        out.write_long(123456789i64);
        out.write(0xFF);
        out.close();
        let bais = ByteArrayInputStream::new(baos.to_byte_array());
        let input = BInputStream::new(bais, 1024);
        assert_eq!(0x01, input.read());
        assert_eq!(42, input.read_int());
        assert_eq!(123456789i64, input.read_long());
        assert_eq!(0xFF, input.read());
    }

    pub fn offset_increments_correctly_with_mixed_operations(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        assert_eq!(0, out.offset);
        out.write(0x01);
        assert_eq!(1, out.offset);
        out.write_int(42);
        assert_eq!(5, out.offset);
        out.write_long(123i64);
        assert_eq!(13, out.offset);
        out.write(0xFF);
        assert_eq!(14, out.offset);
    }

    pub fn padding_aligns_to_word_boundaries(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write(0x01);
        assert_eq!(1, out.offset);
        out.pad();
        assert_eq!(4, out.offset);
        out.write(0x02);
        out.write(0x03);
        assert_eq!(6, out.offset);
        out.pad();
        assert_eq!(8, out.offset);
    }

    pub fn padding_when_already_aligned_does_nothing(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos);
        out.write_int(42);
        assert_eq!(4, out.offset);
        out.pad();
        assert_eq!(4, out.offset);
    }

    pub fn write_identifier_throws_when_identifier_plus_terminator_exceeds_buffer(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos, 10);
        let ten_char_identifier = "0123456789".to_owned();
        let exception = todo!("translate CallExpression at Kotlin line 207");
        todo!("translate CallExpression at Kotlin line 210");
    }

    pub fn write_utf8_string_throws_when_string_plus_terminator_exceeds_buffer(&self) {
        let baos = ByteArrayOutputStream::new();
        let out = BOutputStream::new(baos, 10);
        let ten_char_string = "0123456789".to_owned();
        let exception = todo!("translate CallExpression at Kotlin line 226");
        todo!("translate CallExpression at Kotlin line 229");
    }
}
