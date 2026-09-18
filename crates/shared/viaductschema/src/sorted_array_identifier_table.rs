// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/SortedArrayIdentifierTable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct SortedArrayIdentifierTable {
    sorted_strings: Vec<String>,
    pub size: i32,
}

impl SortedArrayIdentifierTable {
    pub fn new(sorted_strings: Vec<String>) -> Self {
        Self { sorted_strings, size: sorted_strings.len() }
    }

    pub fn get(&self, key: String) -> i32 { find(key).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 13")) }

    pub fn find(&self, key: String) -> Option<i32> {
        let idx = self.sorted_strings.binary_search(key);
        return if idx >= 0 { idx } else { None };
    }

    pub fn key_at(&self, index: i32) -> String { self.sorted_strings[index] }

    pub fn lookup(&self, prefix: String) -> Option<LookupResult> {
        let idx = self.sorted_strings.binary_search(prefix);
        let start = if idx < 0 { -idx - 1 } else { idx };
        let end_idx = self.sorted_strings.binary_search(prefix + '\uFFFF');
        let end_exclusive = if end_idx < 0 { -end_idx - 1 } else { end_idx };
        if start == end_exclusive { return None };
        return IdentifierTable::LookupResult::new(start, end_exclusive, idx >= 0);
    }
}

pub struct SortedArrayIdentifierTable_Companion {

}

impl SortedArrayIdentifierTable_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_strings(&self, strings: Vec<String>) -> SortedArrayIdentifierTable {
        let sorted = strings.to_sorted_set().to_typed_array();
        return SortedArrayIdentifierTable::new(sorted);
    }

    pub fn write(&self, sorted_strings: Vec<String>, out: BOutputStream) {
        todo!("translate ForExpression at Kotlin line 59");
    }

    pub fn read(&self, data: BInputStream, count: i32) -> SortedArrayIdentifierTable {
        let strings = todo!("translate CallExpression at Kotlin line 75");
        return SortedArrayIdentifierTable::new(strings);
    }
}
