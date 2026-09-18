// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/extensions/Factory.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::b_schema_reader::read_b_schema;
use crate::b_schema_writer::write_b_schema;

// Kotlin line 12
pub fn from_binary_file(receiver: Companion, file: File, read_descriptions: bool) -> ViaductSchema { FileInputStream::new(file)::todo!("translate CallExpression at Kotlin line 23") }

// Kotlin line 25
pub fn from_binary_file(receiver: Companion, input: InputStream, read_descriptions: bool) -> ViaductSchema { read_b_schema(input, read_descriptions) }

// Kotlin line 38
pub fn to_binary_file(receiver: ViaductSchema, file: File) {
    FileOutputStream::new(file)::todo!("translate CallExpression at Kotlin line 44");
}

// Kotlin line 47
pub fn to_binary_file(receiver: ViaductSchema, output: OutputStream) {
    write_b_schema(self, output);
}
