// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/common/ArbExt.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;

// Kotlin line 26
pub fn as_sequence<T>(receiver: Gen<T>, rs: RandomSource) -> Vec<T> { generate(rs).todo!("translate CallExpression at Kotlin line 28") }

// Kotlin line 30
pub fn flatten<T>(receiver: Arb<Vec<T>>) -> Arb<T> { Flatten::new(todo!("translate CallExpression at Kotlin line 38")) }

// Kotlin line 40
pub fn map_not_null<T, R>(receiver: Arb<T>, fn_: Box<dyn Fn(T) -> Option<R>>) -> Arb<R> { map(fn_).todo!("translate CallExpression at Kotlin line 43").todo!("translate CallExpression at Kotlin line 43") }

// Kotlin line 45
pub struct Flatten<T> {
    pub underlying: Arb<Iterator<T>>,
    chunk: Option<Iterator<T>>,
}

impl<T> Flatten<T> {
    pub fn new(underlying: Arb<Iterator<T>>) -> Self {
        Self { underlying, chunk: None }
    }

    pub fn edgecase(&self, rs: RandomSource) -> Option<T> {
        if todo!("translate SafeQualifiedExpression at Kotlin line 53") == true { return None };
        let iter = self.underlying.edgecase(rs).unwrap_or_else(|| return None);
        if !iter.has_next() { return None };
        self.chunk = iter;
        return todo!("translate PostfixExpression at Kotlin line 57").next();
    }

    pub fn sample(&self, rs: RandomSource) -> Sample<T> {
        todo!("translate WhileExpression at Kotlin line 61");
        return todo!("translate PostfixExpression at Kotlin line 64").next().as_sample();
    }
}

// Kotlin line 68
pub fn fail_property(message: String, cause: Option<KotlinError>, seed: Option<i64>) { todo!("map exception to Result at Kotlin line 78") }

// Kotlin line 90
pub fn subset<T>(receiver: Arb<HashSet<T>>, range: Option<IntRange>) -> Arb<HashSet<T>> { todo!("translate CallExpression at Kotlin line 96") }

// Kotlin line 109
pub fn arb_subset<T>(receiver: HashSet<T>, range: Option<IntRange>) -> Arb<HashSet<T>> { Arb::constant(self)::subset(range) }

// Kotlin line 115
pub fn non_empty(receiver: Arb<IntRange>) -> Arb<IntRange> { self.todo!("translate CallExpression at Kotlin line 120") }

// Kotlin line 122
pub fn filter_not_null<T>(receiver: Arb<Option<T>>) -> Arb<T> { todo!("translate CallExpression at Kotlin line 124").todo!("translate CallExpression at Kotlin line 124") }

// Kotlin line 126
pub fn zip<T, U>(receiver: Arb<T>, other: Arb<U>) -> Arb<(T, U)> { Arb::todo!("translate CallExpression at Kotlin line 127") }

// Kotlin line 129
pub fn weighted_choose<T>(receiver: Companion, weighted_arb: (f64, Arb<T>), fallback_arb: Arb<T>) -> Arb<T> {
    let weight = weighted_arb.first;
    todo!("translate SafeQualifiedExpression at Kotlin line 139");
    return todo!("translate WhenExpression at Kotlin line 141");
}

// Kotlin line 154
pub fn weighted_choose<T>(receiver: Companion, arbs: Vec<(f64, Arb<T>)>) -> Arb<T> {
    let weighted_arbs = arbs.todo!("translate CallExpression at Kotlin line 160").todo!("translate CallExpression at Kotlin line 161");
    assert!(weighted_arbs.len() > 0);
    return if weighted_arbs.len() == 1 {
        weighted_arbs.first().second;
    } else {
        Arb::choose(weighted_arbs[0], weighted_arbs[1], weighted_arbs.drop(2).to_typed_array());
    };
}

// Kotlin line 176
pub fn unit(receiver: Companion) -> Arb<()> { Arb::of(Unit) }

// Kotlin line 179
pub fn collect<T>(receiver: Vec<Arb<T>>) -> Arb<Vec<T>> { Arb::todo!("translate CallExpression at Kotlin line 186") }
