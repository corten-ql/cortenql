// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/ConstantsEncoder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct ConstantsEncoder {
    pub simple_values: HashSet<String>,
    pub compound_values: HashSet<CompoundConstant>,
    pub max_simple_value_len: i32,
    pub simple_constants_bytes: i32,
    pub compound_constants_bytes: i32,
    pub max_simple_value_len: i32,
    pub sorted_simple_values: Vec<String>,
    pub sorted_compound_values: Vec<CompoundConstant>,
    pub simple_constants_count: i32,
    pub compound_constants_count: i32,
    simple_value_map: HashMap<String, i32>,
    compound_value_map: HashMap<CompoundConstant, i32>,
}

impl ConstantsEncoder {
    pub fn new(simple_values: HashSet<String>, compound_values: HashSet<CompoundConstant>, max_simple_value_len: i32, simple_constants_bytes: i32, compound_constants_bytes: i32) -> Self {
        Self { simple_values, compound_values, max_simple_value_len, simple_constants_bytes, compound_constants_bytes, max_simple_value_len: max_simple_value_len, sorted_simple_values: simple_values.sorted(), sorted_compound_values: compound_values.sorted(), simple_constants_count: self.sorted_simple_values.len() + 1, compound_constants_count: self.sorted_compound_values.len() + 2, simple_value_map: self.sorted_simple_values.with_index().todo!("translate CallExpression at Kotlin line 35"), compound_value_map: self.sorted_compound_values.with_index().todo!("translate CallExpression at Kotlin line 39") }
    }

    pub fn find_ref(&self, value: Option<KotlinAny>) -> i32 {
        return todo!("translate WhenExpression at Kotlin line 50");
    }

    pub fn encode_simple_values(&self, out: BOutputStream) {
        out.write_int(MAGIC_SIMPLE_CONSTANTS);
        out.write(K_NULL_VALUE);
        out.write(0);
        todo!("translate ForExpression at Kotlin line 87");
        out.pad();
    }

    pub fn encode_compound_values(&self, out: BOutputStream, identifier_index: Box<dyn Fn(String) -> i32>) {
        out.write_int(MAGIC_COMPOUND_CONSTANTS);
        out.write_int(EMPTY_LIST_MARKER);
        out.write_int(EMPTY_OBJECT_MARKER);
        todo!("translate ForExpression at Kotlin line 109");
    }
}

pub struct ConstantsEncoder_Builder {
    simple_values: HashSet<String>,
    compound_values: HashSet<CompoundConstant>,
    max_simple_value_len: i32,
    simple_constants_bytes: Inferred,
    compound_constants_bytes: Inferred,
}

impl ConstantsEncoder_Builder {
    pub fn new() -> Self {
        Self { simple_values: HashSet::new(), compound_values: HashSet::new(), max_simple_value_len: 0, simple_constants_bytes: WORD_SIZE + 2, compound_constants_bytes: 3 * WORD_SIZE }
    }

    pub fn add_value(&self, value: Option<KotlinAny>) {
        todo!("translate WhenExpression at Kotlin line 188");
    }

    pub fn build(&self) -> ConstantsEncoder {
        return ConstantsEncoder::new(self.simple_values, self.compound_values, self.max_simple_value_len, self.simple_constants_bytes, self.compound_constants_bytes);
    }
}
