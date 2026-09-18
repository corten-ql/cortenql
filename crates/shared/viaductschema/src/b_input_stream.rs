// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/BInputStream.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub fn len() -> Inferred { 128 * 1024 }

// Kotlin line 9
pub const WORD_SIZE: i32 = 4;

// Kotlin line 12
pub struct BInputStream {
    input: InputStream,
    max_string_length: i32,
    buf_len: i32,
    buf: Inferred,
    pos: i32,
    lim: i32,
    m_offset: i32,
}

impl BInputStream {
    pub fn new(input: InputStream, max_string_length: i32, buf_len: i32) -> Self {
        Self { input, max_string_length, buf_len, buf: ByteArray::new(buf_len), pos: 0, lim: 0, m_offset: 0 }
    }

    fn refill(&self) {
        let remaining = self.lim - self.pos;
        System::arraycopy(self.buf, self.pos, self.buf, 0, remaining);
        let new_bytes = self.input.read(self.buf, remaining, self.buf_len - remaining);
        self.pos = 0;
        self.lim = if new_bytes < 0 {
            if remaining == 0 {
                todo!("map exception to Result at Kotlin line 47");
            } else {
                remaining;
            };
        } else {
            remaining + new_bytes;
        };
    }

    pub fn read(&self) -> i32 {
        if self.pos == self.lim { refill() };
        todo!("translate PostfixExpression at Kotlin line 58");
        return todo!("translate BinaryExpression at Kotlin line 59");
    }

    pub fn read_int(&self) -> i32 {
        if self.lim < self.pos + 4 { refill() };
        self.m_offset += WORD_SIZE;
        let mut result = todo!("translate BinaryExpression at Kotlin line 65");
        result = todo!("translate BinaryExpression at Kotlin line 66");
        result = todo!("translate BinaryExpression at Kotlin line 67");
        result = todo!("translate BinaryExpression at Kotlin line 68");
        return result;
    }

    pub fn read_long(&self) -> i64 {
        if self.lim < self.pos + 8 { refill() };
        self.m_offset += 2 * WORD_SIZE;
        let mut result = (todo!("translate BinaryExpression at Kotlin line 75")).to_long();
        result = todo!("translate BinaryExpression at Kotlin line 76");
        result = todo!("translate BinaryExpression at Kotlin line 77");
        result = todo!("translate BinaryExpression at Kotlin line 78");
        result = todo!("translate BinaryExpression at Kotlin line 79");
        result = todo!("translate BinaryExpression at Kotlin line 80");
        result = todo!("translate BinaryExpression at Kotlin line 81");
        result = todo!("translate BinaryExpression at Kotlin line 82");
        return result;
    }

    pub fn read_identifier(&self) -> String {
        if self.lim < (self.pos + 11) { refill() };
        let mut len = 0;
        todo!("translate WhileExpression at Kotlin line 94");
        if self.buf[self.pos + len] != 0.to_byte() {
            if self.lim < (self.pos + self.max_string_length) { refill() };
            todo!("translate DoWhileExpression at Kotlin line 97");
        };
        let result = String::new(self.buf, self.pos, len, StandardCharsets::iso_8859_1);
        self.pos += len + 1;
        self.m_offset += len + 1;
        return result;
    }

    pub fn read_utf8_string(&self) -> String {
        if self.lim < (self.pos + 21) { refill() };
        let mut len = 0;
        todo!("translate WhileExpression at Kotlin line 120");
        if self.buf[self.pos + len] != 0.to_byte() {
            if self.lim < (self.pos + self.max_string_length) { refill() };
            todo!("translate DoWhileExpression at Kotlin line 123");
        };
        let result = String::new(self.buf, self.pos, len, StandardCharsets::utf_8);
        self.pos += len + 1;
        self.m_offset += len + 1;
        return result;
    }

    pub fn skip_padding(&self) {
        let remainder = self.m_offset.rem(WORD_SIZE);
        let to_read = if remainder == 0 { 0 } else { WORD_SIZE - remainder };
        todo!("translate CallExpression at Kotlin line 136");
    }

    pub fn skip_bytes(&self, count: i32) {
        let mut remaining = count;
        todo!("translate WhileExpression at Kotlin line 141");
    }

    pub fn validate_magic_number(&self, expected: i32, section_name: String) {
        let actual = read_int();
        if expected != actual {
            todo!("map exception to Result at Kotlin line 160");
        };
    }

    pub fn close(&self) {
        self.input.close();
    }
}
