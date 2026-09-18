// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/schema/base/BuilderBase.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait BuilderBase<T> {
    fn build(&self) -> T;
}
