// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/const.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::bit_vector::BitVector;

// Kotlin line 11
pub const MAX_STRING_LEN: i32 = 65536;

// Kotlin line 13
pub fn word_align_mask() -> Inferred { WORD_SIZE - 1 }

// Kotlin line 16
pub const HEADER_SIZE_IN_WORDS: i32 = 18;

// Kotlin line 19
pub const MAGIC_NUMBER: i32 = 0xA75F2B1C.to_int();

// Kotlin line 22
pub const FILE_VERSION: i32 = 0x00000004;

// Kotlin line 25
pub fn file_version_unused_mask() -> Inferred { 0xFFFF0000.to_int() }

// Kotlin line 34
pub const MAGIC_IDENTIFIERS: i32 = 0x49444E54;

// Kotlin line 37
pub const MAGIC_SOURCE_LOCATIONS: i32 = 0x534C4F43;

// Kotlin line 40
pub const MAGIC_SIMPLE_CONSTANTS: i32 = 0x53434F4E;

// Kotlin line 43
pub const MAGIC_COMPOUND_CONSTANTS: i32 = 0x43434F4E;

// Kotlin line 46
pub const MAGIC_TYPE_EXPRS: i32 = 0x54455850;

// Kotlin line 49
pub const MAGIC_ROOT_TYPES: i32 = 0x524F4F54;

// Kotlin line 52
pub const MAGIC_DEFINITIONS: i32 = 0x44454653;

// Kotlin line 55
pub const MAGIC_DEFINITION_STUBS: i32 = 0x53545542;

// Kotlin line 58
pub const MAGIC_DESCRIPTIONS: i32 = 0x44455343;

// Kotlin line 64
pub const K_DIRECTIVE: i32 = todo!("translate BinaryExpression at Kotlin line 64");

// Kotlin line 65
pub const K_ENUM: i32 = todo!("translate BinaryExpression at Kotlin line 65");

// Kotlin line 66
pub const K_INPUT: i32 = todo!("translate BinaryExpression at Kotlin line 66");

// Kotlin line 67
pub const K_INTERFACE: i32 = todo!("translate BinaryExpression at Kotlin line 67");

// Kotlin line 68
pub const K_OBJECT: i32 = todo!("translate BinaryExpression at Kotlin line 68");

// Kotlin line 69
pub const K_SCALAR: i32 = todo!("translate BinaryExpression at Kotlin line 69");

// Kotlin line 70
pub const K_UNION: i32 = todo!("translate BinaryExpression at Kotlin line 70");

// Kotlin line 72
pub fn identifier_terminator_kind_mask() -> Inferred { 0xF0 }

// Kotlin line 77
pub fn identifier_terminator_low_nibble_mask() -> Inferred { 0x0F }

// Kotlin line 87
pub fn idx_mask() -> Inferred { 0x000FFFFF }

// Kotlin line 96
pub fn end_of_list_bit() -> Inferred { todo!("translate BinaryExpression at Kotlin line 101") }

// Kotlin line 103
pub const EMPTY_LIST_MARKER: i32 = -1;

// Kotlin line 106
pub const EMPTY_OBJECT_MARKER: i32 = -2;

// Kotlin line 112
pub struct TexprWordOne {
    pub word: i32,
}

impl TexprWordOne {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn base_type_nullable(&self) -> Inferred { (0 != (todo!("translate BinaryExpression at Kotlin line 116"))) }

    pub fn code(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 118") }

    pub fn needs_word_two(&self) -> Inferred { (code() == TWO_WORD_CODE) }

    pub fn list_nullable_vec(&self) -> Inferred { todo!("translate PostfixExpression at Kotlin line 122") }

    pub fn type_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 124") }
}

pub struct TexprWordOne_Companion {
    pub base_type_nullable_bit: Inferred,
    pub two_word_code: Inferred,
    pub unused_mask: Inferred,
    pub vec_to_code: HashMap<BitVector, i32>,
    pub code_to_vec: HashMap<i32, BitVector>,
}

impl TexprWordOne_Companion {
    pub fn new() -> Self {
        Self { base_type_nullable_bit: todo!("translate BinaryExpression at Kotlin line 136"), two_word_code: 0b111, unused_mask: 0x0FF00000, vec_to_code: map_of(todo!("translate BinaryExpression at Kotlin line 152"), todo!("translate BinaryExpression at Kotlin line 153"), todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 155"), todo!("translate BinaryExpression at Kotlin line 156"), todo!("translate BinaryExpression at Kotlin line 157"), todo!("translate BinaryExpression at Kotlin line 158")), code_to_vec: self.vec_to_code.entries.todo!("translate CallExpression at Kotlin line 167") }
    }

    fn encode(&self, base_type_idx: i32, te: TypeExpr<KotlinAny>) -> i32 {
        let code = todo!("translate BinaryExpression at Kotlin line 131");
        let base_nullable_bit = todo!("translate BinaryExpression at Kotlin line 132");
        return todo!("translate BinaryExpression at Kotlin line 133");
    }

    pub fn bv(&self, bits: i32, size: i32) -> BitVector { BitVector::Builder::new()::add(bits.to_long(), size)::build() }

    pub fn type_expr_byte_size(&self, te: TypeExpr<KotlinAny>) -> Inferred { if self.vec_to_code[te.list_nullable] != None { WORD_SIZE } else { 2 * WORD_SIZE } }
}

// Kotlin line 178
pub struct TexprWordTwo {
    pub word: i32,
}

impl TexprWordTwo {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn list_depth(&self) -> i32 { todo!("translate BinaryExpression at Kotlin line 182") }

    pub fn list_nullable_vec(&self) -> BitVector {
        let depth = list_depth();
        return TexprWordOne::bv(todo!("translate BinaryExpression at Kotlin line 186"), depth);
    }
}

pub struct TexprWordTwo_Companion {
    pub max_list_depth: i32,
}

impl TexprWordTwo_Companion {
    pub fn new() -> Self {
        Self { max_list_depth: 27 }
    }

    fn encode(&self, te: TypeExpr<KotlinAny>) -> i32 {
        let depth = te.list_depth.todo!("translate CallExpression at Kotlin line 193").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 194"));
        return todo!("translate BinaryExpression at Kotlin line 195");
    }
}

// Kotlin line 203
pub const UNDEFINED_ROOT_MARKER: i32 = -1;

// Kotlin line 209
pub struct DirectiveInfo {
    pub word: i32,
}

impl DirectiveInfo {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn is_repeatable(&self) -> Inferred { self.word.is_bit_set(REPEATABLE_BIT) }

    pub fn has_args(&self) -> Inferred { self.word.is_bit_set(HAS_ARGS_BIT) }

    pub fn allowed_locations(&self) -> HashSet<Location> {
        let mutable_locations = HashSet::new();
        todo!("translate ForExpression at Kotlin line 219");
        return mutable_locations;
    }
}

pub struct DirectiveInfo_Companion {
    pub repeatable_bit: Inferred,
    pub location_start_bit: i32,
    pub has_args_bit: Inferred,
    pub unused_mask: Inferred,
}

impl DirectiveInfo_Companion {
    pub fn new() -> Self {
        Self { repeatable_bit: 0x00000001, location_start_bit: 1, has_args_bit: todo!("translate BinaryExpression at Kotlin line 230"), unused_mask: 0x7FF00000 }
    }

    fn encode(&self, directive: Directive) -> i32 {
        let mut info = 0;
        if directive.is_repeatable {
            info = todo!("translate BinaryExpression at Kotlin line 244");
        };
        todo!("translate ForExpression at Kotlin line 248");
        if directive.args.is_not_empty() {
            info = todo!("translate BinaryExpression at Kotlin line 254");
        };
        return info;
    }
}

// Kotlin line 265
pub fn is_list_constant() -> Inferred { (todo!("translate BinaryExpression at Kotlin line 266")) }

// Kotlin line 274
pub const K_NULL_VALUE: i32 = 0x10;

// Kotlin line 277
pub const K_INT_VALUE: i32 = 0x20;

// Kotlin line 280
pub const K_FLOAT_VALUE: i32 = 0x30;

// Kotlin line 283
pub const K_STRING_VALUE: i32 = 0x40;

// Kotlin line 286
pub const K_BOOLEAN_VALUE: i32 = 0x50;

// Kotlin line 289
pub const K_ENUM_VALUE: i32 = 0x60;

// Kotlin line 292
pub fn simple_constant_kind_mask() -> Inferred { 0xF0 }

// Kotlin line 295
pub fn simple_constant_kind_low_nibble_mask() -> Inferred { 0x0F }

// Kotlin line 298
#[derive(Debug, Clone, PartialEq)]
pub struct ListConstant {
    pub depth: i32,
    pub elements: Vec<Option<KotlinAny>>,
    pub key: Inferred,
}

impl ListConstant {
    pub fn new(depth: i32, elements: Vec<Option<KotlinAny>>) -> Self {
        Self { depth, elements, key: elements }
    }
}

// Kotlin line 308
#[derive(Debug, Clone, PartialEq)]
pub struct InputObjectConstant {
    pub depth: i32,
    pub field_pairs: HashMap<String, Option<KotlinAny>>,
    pub key: Inferred,
}

impl InputObjectConstant {
    pub fn new(depth: i32, field_pairs: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { depth, field_pairs, key: field_pairs }
    }
}

// Kotlin line 318
pub trait CompoundConstant {
    fn depth(&self) -> i32;
    fn key(&self) -> Option<KotlinAny>;
    fn compare_to(&self, other: CompoundConstant) -> i32 {
        let depth_cmp = self.depth.compare_to(other.depth);
        if depth_cmp != 0 { return depth_cmp };
        return self.key.hash_code().compare_to(other.key.hash_code());
    }
}

// Kotlin line 339
pub fn extract(receiver: i32, mask: i32) -> i32 { todo!("translate BinaryExpression at Kotlin line 346") }

// Kotlin line 348
pub fn is_zero(receiver: i32, mask: i32) -> bool { 0 == (todo!("translate BinaryExpression at Kotlin line 349")) }

// Kotlin line 351
pub fn is_bit_set(receiver: i32, bit_mask: i32) -> bool { 0 != (todo!("translate BinaryExpression at Kotlin line 355")) }

// Kotlin line 357
pub fn padding_to4(bytes: i32) -> i32 { todo!("translate BinaryExpression at Kotlin line 361") }
