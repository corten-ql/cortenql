// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/TypeDefData.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
#[derive(Debug, Clone, PartialEq)]
pub struct TypeDefData<D, E> {
    pub def: D,
    pub extension_defs: Vec<E>,
}

impl<D, E> TypeDefData<D, E> {
    pub fn new(def: D, extension_defs: Vec<E>) -> Self {
        Self { def, extension_defs }
    }
}
