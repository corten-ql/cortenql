// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ErrorAccumulatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::async_extensions::parallel_map;

// Kotlin line 16
pub struct ErrorAccumulatorTest {
    err1: Inferred,
    err2: Inferred,
}

impl ErrorAccumulatorTest {
    pub fn new() -> Self {
        Self { err1: mk_error("/x".to_owned()), err2: mk_error("/y".to_owned()) }
    }

    fn mk_error(&self, path: String) -> GraphQLError { ExceptionWhileDataFetching::new(ResultPath::parse(path), RuntimeException::new(), SourceLocation::empty) }

    pub fn is_empty(&self) {
        assert!(ErrorAccumulator::new()::is_empty());
        assert_false(ErrorAccumulator::new()::todo!("translate CallExpression at Kotlin line 30")::is_empty());
    }

    pub fn add_distinct_errors(&self) {
        let acc = ErrorAccumulator::new();
        acc.add(self.err1);
        acc.add(self.err2);
        assert_eq!(vec![self.err1, self.err2], acc.to_list());
    }

    pub fn add_repeated_errors(&self) {
        let acc = ErrorAccumulator::new();
        acc.add(self.err1);
        acc.add(self.err1);
        assert!(acc.to_list() == vec![self.err1]);
    }

    pub fn add_all_empty(&self) {
        let acc = ErrorAccumulator::new();
        acc.add_all(vec![]);
        assert!(acc.is_empty());
    }

    pub fn add_all_distinct_errors(&self) {
        let acc = ErrorAccumulator::new();
        acc.add_all(vec![self.err1, self.err2]);
        assert!(acc.to_list() == vec![self.err1, self.err2]);
    }

    pub fn add_all_repeated_errors(&self) {
        let acc = ErrorAccumulator::new();
        acc.add_all(vec![self.err1, self.err1]);
        assert!(acc.to_list() == vec![self.err1]);
    }

    pub fn plus_assign_single_distinct(&self) {
        let acc = ErrorAccumulator::new();
        acc += self.err1;
        acc += self.err2;
        assert!(acc.to_list() == vec![self.err1, self.err2]);
    }

    pub fn plus_assign_single_repeated(&self) {
        let acc = ErrorAccumulator::new();
        acc += self.err1;
        acc += self.err1;
        assert!(acc.to_list() == vec![self.err1]);
    }

    pub fn plus_assign_multiple_distinct(&self) {
        let acc = ErrorAccumulator::new();
        acc += vec![self.err1, self.err2];
        assert!(acc.to_list() == vec![self.err1, self.err2]);
    }

    pub fn plus_assign_multiple_repeated(&self) {
        let acc = ErrorAccumulator::new();
        acc += vec![self.err1, self.err1];
        assert!(acc.to_list() == vec![self.err1]);
    }

    pub fn to_list_is_immutable(&self) {
        let acc = ErrorAccumulator::new();
        assert!(acc.is_empty());
        acc.to_list().todo!("translate CallExpression at Kotlin line 107");
        assert!(acc.is_empty());
    }

    pub fn add_is_threadsafe(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn to_list_returns_errors_in_sorted_order(&self) {
        let acc = ErrorAccumulator::new();
        let errors = (1 ..= 1_000).todo!("translate CallExpression at Kotlin line 150");
        errors.shuffled().todo!("translate CallExpression at Kotlin line 156");
        assert_eq!(errors, acc.to_list());
    }
}
