// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/IdentifierTable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait IdentifierTable {
    fn size(&self) -> i32;
    fn get(&self, key: String) -> i32;
    fn find(&self, key: String) -> Option<i32>;
    fn key_at(&self, index: i32) -> String;
    fn lookup(&self, prefix: String) -> Option<LookupResult>;
}

pub struct IdentifierTable_LookupResult {
    pub start: i32,
    pub end_exclusive: i32,
    pub exact_match: bool,
    pub end_inclusive: i32,
}

impl IdentifierTable_LookupResult {
    pub fn new(start: i32, end_exclusive: i32, exact_match: bool) -> Self {
        Self { start, end_exclusive, exact_match, end_inclusive: todo!("derive property at Kotlin line 48") }
    }

    pub fn is_empty(&self) -> bool { self.start >= self.end_exclusive }

    pub fn contains(&self, value: i32) -> bool { todo!("translate BinaryExpression at Kotlin line 53") }

    pub fn iterator(&self) -> Iterator<i32> { (self.start .. self.end_exclusive).iterator() }

    pub fn as_progression(&self) -> IntProgression { self.start .. self.end_exclusive }

    pub fn to_list(&self) -> Vec<i32> { (self.start .. self.end_exclusive).to_list() }
}
