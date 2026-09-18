// Draft only. Source core/shared/mapping/src/testFixtures/kotlin/viaduct/mapping/test/DomainValidator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::arb_ir::object_ir;
use vd_engine_api::engine_schema::EngineSchema;
use crate::conv::Conv;
use crate::domain::Domain;
use crate::ir::IR;
use vd_shared_utils::option::None;
use vd_shared_utils::option::Option;
use vd_shared_utils::option::Some;

// Kotlin line 21
pub const DEFAULT_ITER: i32 = 1_000;

// Kotlin line 23
pub struct DomainValidator<From, To> {
    from_gen: Arb<From>,
    conv: Conv<From, To>,
    random: RandomSource,
    equals: Equals<From>,
}

impl<From, To> DomainValidator<From, To> {
    pub fn new(from_gen: Arb<From>, conv: Conv<From, To>, random: RandomSource, equals: Equals<From>) -> Self {
        Self { from_gen, conv, random, equals }
    }

    pub fn check_all(&self, iter: i32) {
        check_all(self.from_gen, iter);
    }

    fn check_all(&self, value_gen: Arb<From>, iter: i32) {
        todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn check(&self, value: From) -> Inferred { check_or_throw(value) }

    fn check_or_throw(&self, expected: From, seed: Option<i64>) {
        try_roundtrip(expected).todo!("translate CallExpression at Kotlin line 63").todo!("translate CallExpression at Kotlin line 65");
    }

    fn try_roundtrip(&self, value: From) -> Result<Option<From>> { todo!("translate CallExpression at Kotlin line 77").todo!("translate CallExpression at Kotlin line 79") }
}

pub struct DomainValidator_Companion {

}

impl DomainValidator_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke<From>(&self, domain: Domain<From>, schema: GraphQLSchema, random: RandomSource, cfg: Config, equals_fn: Option<Function2<From, From, bool>>) -> DomainValidator<From, Object> { DomainValidator::new(Arb::object_ir(EngineSchema::new(schema), cfg)::map(domain.conv.inverse()), domain.conv, random, Equals::new(equals_fn)) }

    pub fn invoke<From>(&self, domain: Domain<From>, generator: Arb<From>, random: RandomSource, equals_fn: Option<Function2<From, From, bool>>) -> DomainValidator<From, Object> { DomainValidator::new(generator, domain.conv, random, Equals::new(equals_fn)) }
}

pub trait DomainValidator_Companion_Equals<T> {

}

pub struct DomainValidator_Companion_Equals_Natural<T> {

}

impl<T> DomainValidator_Companion_Equals_Natural<T> {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, a: T, b: T) -> Inferred { a == b }
}

pub struct DomainValidator_Companion_Equals_Fn<T> {
    pub fn_: Function2<T, T, bool>,
}

impl<T> DomainValidator_Companion_Equals_Fn<T> {
    pub fn new(fn_: Function2<T, T, bool>) -> Self {
        Self { fn_ }
    }

    pub fn invoke(&self, a: T, b: T) -> bool { fn_(a, b) }
}

pub struct DomainValidator_Companion_Equals_Companion {

}

impl DomainValidator_Companion_Equals_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke<T>(&self, fn_: Option<Function2<T, T, bool>>) -> Equals<T> { todo!("translate SafeQualifiedExpression at Kotlin line 153").unwrap_or_else(|| Natural::new()) }
}

// Kotlin line 159
pub struct ValueRoundtripError {
    pub expected: Option<KotlinAny>,
    pub actual: Option<KotlinAny>,
    pub seed: Option<i64>,
    pub message: String,
}

impl ValueRoundtripError {
    pub fn new(expected: Option<KotlinAny>, actual: Option<KotlinAny>, seed: Option<i64>) -> Self {
        Self { expected, actual, seed, message: todo!("derive property at Kotlin line 164") }
    }
}

// Kotlin line 171
pub struct RoundtripError {
    pub expected: Option<KotlinAny>,
    pub cause: KotlinError,
    pub seed: Option<i64>,
    pub message: String,
}

impl RoundtripError {
    pub fn new(expected: Option<KotlinAny>, cause: KotlinError, seed: Option<i64>) -> Self {
        Self { expected, cause, seed, message: todo!("derive property at Kotlin line 176") }
    }
}
