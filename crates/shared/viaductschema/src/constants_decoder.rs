// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/ConstantsDecoder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ConstantsDecoder {
    identifiers: IdentifiersDecoder,
    simple_constants: Vec<String>,
    compound_constants: Vec<u8>,
    compound_constant_starts: Vec<i32>,
}

impl ConstantsDecoder {
    pub fn new(identifiers: IdentifiersDecoder, simple_constants: Vec<String>, compound_constants: Vec<u8>, compound_constant_starts: Vec<i32>) -> Self {
        Self { identifiers, simple_constants, compound_constants, compound_constant_starts }
    }

    pub fn decode_constant(&self, constant_ref: i32) -> Literal {
        return if constant_ref < self.simple_constants.len() {
            decode_simple_constant(constant_ref);
        } else {
            let compound_idx = constant_ref - self.simple_constants.len();
            decode_compound_constant(compound_idx);
        };
    }

    fn decode_simple_constant(&self, idx: i32) -> Literal {
        let encoded_str = self.simple_constants[idx];
        if encoded_str.is_not_empty() && encoded_str[0].code == K_NULL_VALUE {
            return ViaductSchema::null;
        };
        return ValueStringConverter::string_to_simple_value(encoded_str);
    }

    pub fn decode_compound_constant(&self, compound_idx: i32) -> Literal {
        let offset = self.compound_constant_starts[compound_idx];
        let first_word = read_int_at(offset);
        if first_word == EMPTY_LIST_MARKER {
            return ViaductSchema::list_literal::of(vec![]);
        };
        if first_word == EMPTY_OBJECT_MARKER {
            return ViaductSchema::object_literal::of(HashMap::new());
        };
        return if (todo!("translate BinaryExpression at Kotlin line 159")) != 0 {
            decode_list_constant(offset);
        } else {
            decode_input_object_constant(offset);
        };
    }

    fn decode_list_constant(&self, start_offset: i32) -> ListLiteral {
        let elements = vec![];
        let mut offset = start_offset;
        let mut word = read_int_at(offset);
        todo!("translate WhileExpression at Kotlin line 171");
        return ViaductSchema::list_literal::of(elements);
    }

    fn decode_input_object_constant(&self, start_offset: i32) -> ObjectLiteral {
        let fields = HashMap::new();
        let mut offset = start_offset;
        todo!("translate WhileExpression at Kotlin line 186");
        return ViaductSchema::object_literal::of(fields);
    }

    fn read_int_at(&self, offset: i32) -> i32 {
        let b0 = todo!("translate BinaryExpression at Kotlin line 202");
        let b1 = todo!("translate BinaryExpression at Kotlin line 203");
        let b2 = todo!("translate BinaryExpression at Kotlin line 204");
        let b3 = todo!("translate BinaryExpression at Kotlin line 205");
        return todo!("translate BinaryExpression at Kotlin line 206");
    }
}

pub struct ConstantsDecoder_Companion {

}

impl ConstantsDecoder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_file(&self, data: BInputStream, header: HeaderSection, identifiers: IdentifiersDecoder) -> ConstantsDecoder {
        data.validate_magic_number(MAGIC_SIMPLE_CONSTANTS, "simple constants".to_owned());
        let simple_constants = todo!("translate CallExpression at Kotlin line 40");
        data.skip_padding();
        data.validate_magic_number(MAGIC_COMPOUND_CONSTANTS, "compound constants".to_owned());
        let compound_constant_data_bytes = header.compound_constant_bytes - WORD_SIZE;
        let compound_constants = ByteArray::new(compound_constant_data_bytes);
        todo!("translate ForExpression at Kotlin line 51");
        let compound_constant_starts = IntArray::new(header.compound_constant_count);
        let mut offset = 0;
        todo!("translate ForExpression at Kotlin line 58");
        return ConstantsDecoder::new(identifiers, simple_constants, compound_constants, compound_constant_starts);
    }

    fn size_of_compound_constant(&self, compound_constants: Vec<u8>, start_offset: i32) -> i32 {
        let first_word = read_int_at(compound_constants, start_offset);
        if first_word == EMPTY_LIST_MARKER { return 4 };
        if first_word == EMPTY_OBJECT_MARKER { return 4 };
        let mut size = 4;
        let mut word = first_word;
        let is_list = (todo!("translate BinaryExpression at Kotlin line 88")) != 0;
        if is_list {
            todo!("translate WhileExpression at Kotlin line 92");
        } else {
            todo!("translate WhileExpression at Kotlin line 98");
            size += 4;
        };
        return size;
    }

    fn read_int_at(&self, compound_constants: Vec<u8>, offset: i32) -> i32 {
        let b0 = todo!("translate BinaryExpression at Kotlin line 113");
        let b1 = todo!("translate BinaryExpression at Kotlin line 114");
        let b2 = todo!("translate BinaryExpression at Kotlin line 115");
        let b3 = todo!("translate BinaryExpression at Kotlin line 116");
        return todo!("translate BinaryExpression at Kotlin line 117");
    }
}
