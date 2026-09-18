// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/TypeType.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeType {
    Interface,
    Object,
    Input,
    Union,
    Scalar,
    Enum,
    Directive
}
