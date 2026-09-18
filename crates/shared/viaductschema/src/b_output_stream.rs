// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/BOutputStream.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub fn buf_size() -> Inferred { 128 * 1024 }

// Kotlin line 11
pub struct BOutputStream {
    output: OutputStream,
    buf_len: i32,
    buf: Inferred,
    pub offset: i32,
    m_offset: i32,
}

impl BOutputStream {
    pub fn new(output: OutputStream, buf_len: i32) -> Self {
        Self { output, buf_len, buf: ByteBuffer::allocate(buf_len)::order(ByteOrder::little_endian), offset: todo!("derive property at Kotlin line 24"), m_offset: 0 }
    }

    fn assure_capacity(&self, sz: i32) -> ByteBuffer {
        if sz > self.buf_len {
            todo!("map exception to Result at Kotlin line 29");
        };
        if self.buf.position() + sz >= self.buf.capacity() {
            self.output.write(self.buf.array(), 0, self.buf.position());
            self.buf.clear();
        };
        self.m_offset += sz;
        return self.buf;
    }

    pub fn write(&self, b: i32) {
        assure_capacity(1);
        self.buf.put(b.to_byte());
    }

    pub fn write_int(&self, i: i32) {
        assure_capacity(WORD_SIZE).put_int(i);
    }

    pub fn write_long(&self, l: i64) {
        assure_capacity(2 * WORD_SIZE).put_long(l);
    }

    pub fn write_identifier(&self, s: String) {
        assure_capacity(s.len() + 1);
        todo!("translate ForExpression at Kotlin line 57");
        self.buf.put(0);
    }

    pub fn write_utf8_string(&self, s: String) {
        let bytes = s.to_byte_array(StandardCharsets::utf_8);
        assure_capacity(bytes.len() + 1);
        self.buf.put(bytes);
        self.buf.put(0);
    }

    pub fn pad(&self) {
        let remainder = self.m_offset.rem(WORD_SIZE);
        let to_write = if remainder == 0 { 0 } else { WORD_SIZE - remainder };
        assure_capacity(to_write);
        todo!("translate CallExpression at Kotlin line 75");
    }

    pub fn close(&self) {
        self.output.write(self.buf.array(), 0, self.buf.position());
        self.output.close();
    }
}
