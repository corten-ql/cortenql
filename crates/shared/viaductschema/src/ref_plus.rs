// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/RefPlus.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub fn flag_0_bit() -> Inferred { (todo!("translate BinaryExpression at Kotlin line 13")) }

// Kotlin line 14
pub fn flag_1_bit() -> Inferred { (todo!("translate BinaryExpression at Kotlin line 14")) }

// Kotlin line 15
pub fn flag_2_bit() -> Inferred { (todo!("translate BinaryExpression at Kotlin line 15")) }

// Kotlin line 17
pub fn refplus_unused_mask() -> Inferred { 0x0FF00000 }

// Kotlin line 24
pub struct DefinitionRefPlus {
    pub word: i32,
}

impl DefinitionRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 43") }

    pub fn has_implemented_types(&self) -> Inferred { self.word.is_bit_set(FLAG_1_BIT) }

    pub fn has_applied_directives(&self) -> Inferred { self.word.is_bit_set(FLAG_0_BIT) }

    pub fn has_next(&self) -> Inferred { 0 <= self.word }
}

// Kotlin line 55
pub struct FieldRefPlus {
    pub word: i32,
}

impl FieldRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 86") }

    pub fn has_default_value(&self) -> Inferred { self.word.is_bit_set(FLAG_1_BIT) }

    pub fn has_arguments(&self) -> Inferred { self.word.is_bit_set(FLAG_2_BIT) }

    pub fn has_applied_directives(&self) -> Inferred { self.word.is_bit_set(FLAG_0_BIT) }

    pub fn has_next(&self) -> Inferred { 0 <= self.word }
}

// Kotlin line 101
pub type InputLikeFieldRefPlus = FieldRefPlus;

// Kotlin line 103
pub type OutputFieldRefPlus = FieldRefPlus;

// Kotlin line 105
pub struct AppliedDirectiveRefPlus {
    pub word: i32,
}

impl AppliedDirectiveRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 122") }

    pub fn has_arguments(&self) -> Inferred { self.word.is_bit_set(FLAG_1_BIT) }

    pub fn has_next(&self) -> Inferred { 0 <= self.word }
}

// Kotlin line 131
pub struct AppliedDirectiveArgRefPlus {
    pub word: i32,
}

impl AppliedDirectiveArgRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 146") }

    pub fn has_next(&self) -> Inferred { 0 <= self.word }
}

// Kotlin line 152
pub struct EnumValueRefPlus {
    pub word: i32,
}

impl EnumValueRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 171") }

    pub fn has_applied_directives(&self) -> Inferred { self.word.is_bit_set(FLAG_0_BIT) }

    pub fn has_next(&self) -> Inferred { 0 <= self.word }
}

// Kotlin line 180
pub struct StubRefPlus {
    pub word: i32,
}

impl StubRefPlus {
    pub fn new(word: i32) -> Self {
        Self { word }
    }

    pub fn get_identifier_index(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 193") }

    pub fn get_kind_code(&self) -> Inferred { todo!("translate BinaryExpression at Kotlin line 196") }
}
