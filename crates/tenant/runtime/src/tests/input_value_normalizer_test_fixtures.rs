// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/testing/InputValueNormalizerTestFixtures.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedValue {
    pub raw: Option<KotlinAny>,
    pub normalized: Option<KotlinAny>,
}

impl NormalizedValue {
    pub fn new(raw: Option<KotlinAny>, normalized: Option<KotlinAny>) -> Self {
        Self { raw, normalized }
    }
}

// Kotlin line 13
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedVariables {
    pub raw: HashMap<String, Option<KotlinAny>>,
    pub normalized: HashMap<String, Option<KotlinAny>>,
}

impl NormalizedVariables {
    pub fn new(raw: HashMap<String, Option<KotlinAny>>, normalized: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { raw, normalized }
    }
}

// Kotlin line 18
pub fn normalized_variables(receiver: Companion, leaf: Arb<NormalizedValue>, depth: i32) -> Arb<NormalizedVariables> { Arb::list(normalized_value(leaf, depth), 1 ..= 4)::todo!("translate CallExpression at Kotlin line 22") }

// Kotlin line 29
fn normalized_value(leaf: Arb<NormalizedValue>, depth: i32) -> Arb<NormalizedValue> {
    if depth == 0 {
        return leaf;
    };
    let nested = normalized_value(leaf, depth - 1);
    return Arb::choice(leaf, Arb::list(nested, 0 ..= 3)::todo!("translate CallExpression at Kotlin line 40"), Arb::list(nested, 0 ..= 3)::todo!("translate CallExpression at Kotlin line 46"), Arb::list(nested, 0 ..= 3)::todo!("translate CallExpression at Kotlin line 52"));
}
