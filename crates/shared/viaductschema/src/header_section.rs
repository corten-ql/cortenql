// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/HeaderSection.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct HeaderSection {
    pub max_string_len: i32,
    pub identifier_count: i32,
    pub identifier_bytes: i32,
    pub definition_stub_count: i32,
    pub source_location_count: i32,
    pub source_location_bytes: i32,
    pub type_expr_section_bytes: i32,
    pub type_expr_count: i32,
    pub directive_count: i32,
    pub type_def_count: i32,
    pub simple_constant_count: i32,
    pub simple_constant_bytes: i32,
    pub compound_constant_count: i32,
    pub compound_constant_bytes: i32,
    pub description_count: i32,
    pub description_bytes: i32,
    pub magic_number: i32,
    pub version: i32,
}

impl HeaderSection {
    pub fn new(max_string_len: i32, identifier_count: i32, identifier_bytes: i32, definition_stub_count: i32, source_location_count: i32, source_location_bytes: i32, type_expr_section_bytes: i32, type_expr_count: i32, directive_count: i32, type_def_count: i32, simple_constant_count: i32, simple_constant_bytes: i32, compound_constant_count: i32, compound_constant_bytes: i32, description_count: i32, description_bytes: i32, magic_number: i32, version: i32) -> Self {
        Self { max_string_len, identifier_count, identifier_bytes, definition_stub_count, source_location_count, source_location_bytes, type_expr_section_bytes, type_expr_count, directive_count, type_def_count, simple_constant_count, simple_constant_bytes, compound_constant_count, compound_constant_bytes, description_count, description_bytes, magic_number, version }
    }

    pub fn encode(&self, out: BOutputStream) {
        out.write_int(self.magic_number);
        out.write_int(self.version);
        out.write_int(self.max_string_len);
        out.write_int(self.identifier_count);
        out.write_int(self.identifier_bytes);
        out.write_int(self.definition_stub_count);
        out.write_int(self.source_location_count);
        out.write_int(self.source_location_bytes);
        out.write_int(self.type_expr_section_bytes);
        out.write_int(self.type_expr_count);
        out.write_int(self.directive_count);
        out.write_int(self.type_def_count);
        out.write_int(self.simple_constant_count);
        out.write_int(self.simple_constant_bytes);
        out.write_int(self.compound_constant_count);
        out.write_int(self.compound_constant_bytes);
        out.write_int(self.description_count);
        out.write_int(self.description_bytes);
    }
}

pub struct HeaderSection_Companion {

}

impl HeaderSection_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from(&self, schema_info: SchemaInfo, constants_encoder: ConstantsEncoder) -> HeaderSection {
        let directive_count = schema_info.input_schema.directives.values.len();
        let type_def_count = schema_info.input_schema.types.values.len();
        return HeaderSection::new(schema_info.max_identifier_or_source_name_len, schema_info.identifiers.len(), schema_info.identifier_bytes, directive_count + type_def_count, schema_info.source_name_count, schema_info.source_name_bytes, WORD_SIZE + schema_info.type_exprs.keys.todo!("translate CallExpression at Kotlin line 59"), schema_info.type_exprs.len(), directive_count, type_def_count, constants_encoder.simple_constants_count, constants_encoder.simple_constants_bytes, constants_encoder.compound_constants_count, constants_encoder.compound_constants_bytes, schema_info.description_count, schema_info.description_bytes);
    }

    pub fn decode(&self, data: BInputStream) -> Inferred { HeaderSection::new(data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int(), data.read_int())::todo!("translate CallExpression at Kotlin line 92") }
}
