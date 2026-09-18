// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/common/CheckedArb.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub trait CheckedArb<T> {
    fn arb(&self) -> Arb<T>;
    fn check(&self) -> Box<dyn Fn(T) -> ()>;
    fn min_violation(&self, comparator: Comparator<T>, rs: RandomSource, iter: i32, print_every: i32, out: PrintStream) -> Option<Violation<T>> { self.arb.as_sequence(rs).take(iter).todo!("translate CallExpression at Kotlin line 29") }
    fn seed_march(&self, starting_seed: i64, max_iter: i32, print_every: i32, out: PrintStream) -> Option<Violation<T>> {
        let mut iter = 0;
        todo!("translate WhileExpression at Kotlin line 61");
        return None;
    }
}

// Kotlin line 80
#[derive(Debug, Clone, PartialEq)]
pub struct Violation<T> {
    pub value: Option<T>,
    pub err: KotlinError,
    pub seed: i64,
}

impl<T> Violation<T> {
    pub fn new(value: Option<T>, err: KotlinError, seed: i64) -> Self {
        Self { value, err, seed }
    }
}

// Kotlin line 83
pub fn with_check<T>(receiver: Arb<T>, check: Box<dyn Fn(T) -> ()>) -> CheckedArb<T> { CheckedArb::new(self, check) }
