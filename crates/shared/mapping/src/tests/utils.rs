// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/Utils.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub fn assert_roundtrip<From, To>(conv: Conv<From, To>, from: From, to: To) {
    assert_eq!(to, conv(from));
    assert_eq!(from, conv.invert(to));
}
