// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/CheckedArbTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 19
pub struct CheckedArbTest {

}

impl CheckedArbTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn check_evaluates_the_value(&self) {
        let mut checked_value: Option<i32> = None;
        let checked_arb = Arb::constant(1)::todo!("translate CallExpression at Kotlin line 23");
        checked_arb.assert!(2);
        assert_eq!(2, checked_value);
    }

    pub fn min_violation_succeeds(&self) {
        let mv = Arb::constant(1)::todo!("translate CallExpression at Kotlin line 33")::min_violation(Comparator::natural_order(), random_source);
        assert_null(mv);
    }

    pub fn min_violation_suppresses_output_when_print_every_is_zero(&self) {
        let out = ByteArrayOutputStream::new();
        let mv = Arb::int(0 ..= 100)::todo!("translate CallExpression at Kotlin line 42")::min_violation(Comparator::natural_order(), random_source, iterations, 0, PrintStream::new(out));
        assert_null(mv);
        assert_eq!("".to_owned(), out.to_string());
    }

    pub fn min_violation_fails(&self) {
        let err = RuntimeException::new();
        let mv = Arb::int(0 ..= 5)::todo!("translate CallExpression at Kotlin line 58")::min_violation(Comparator::natural_order(), random_source);
        assert_eq!(Violation::new(0, err, seed), mv);
    }

    pub fn min_violation_honors_negative_comparator_results(&self) {
        let err = RuntimeException::new();
        let values = vec![4, 2, 1];
        let mut arb = todo!("translate ObjectLiteralExpression at Kotlin line 69");
        let mv = arb.todo!("translate CallExpression at Kotlin line 76").min_violation(todo!("translate CallExpression at Kotlin line 78"), random_source, values.len());
        assert_eq!(Violation::new(1, err, seed), mv);
    }

    pub fn seed_march_succeeds(&self) {
        let result = Arb::int(0 ..= 100)::todo!("translate CallExpression at Kotlin line 94")::seed_march(iterations, -1);
        assert_null(result);
    }

    pub fn seed_march_fails(&self) {
        let mut count_down = 3;
        let err = RuntimeException::new();
        let result = Arb::constant(1)::todo!("translate CallExpression at Kotlin line 104")::seed_march(iterations, -1);
        assert_eq!(Violation::new(1, err, 3), result);
    }

    pub fn seed_march_returns_generator_failures_with_seed(&self) {
        let err = RuntimeException::new();
        let arb = todo!("translate ObjectLiteralExpression at Kotlin line 116");
        let result = arb.todo!("translate CallExpression at Kotlin line 127").seed_march(3, 3, -1);
        assert_null(todo!("translate SafeQualifiedExpression at Kotlin line 129"));
        assert_same(err, todo!("translate SafeQualifiedExpression at Kotlin line 130"));
        assert_eq!(5, todo!("translate SafeQualifiedExpression at Kotlin line 131"));
    }

    pub fn seed_march_returns_assertion_failures(&self) {
        let result = Arb::constant(1)::todo!("translate CallExpression at Kotlin line 137")::seed_march(1, -1);
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 139"));
        assert_eq!(0, todo!("translate SafeQualifiedExpression at Kotlin line 140"));
        todo!("translate SafeQualifiedExpression at Kotlin line 141").should_be_instance_of();
    }

    pub fn seed_march_suppress_output(&self) {
        let out = ByteArrayOutputStream::new();
        Arb::int(0 ..= 100)::todo!("translate CallExpression at Kotlin line 148")::seed_march(iterations, -1, PrintStream::new(out));
        todo!("translate BinaryExpression at Kotlin line 150");
    }

    pub fn seed_march_print_every(&self) {
        let out = ByteArrayOutputStream::new();
        Arb::int(0 ..= 50)::todo!("translate CallExpression at Kotlin line 157")::seed_march(3, 40, 10, PrintStream::new(out));
        todo!("translate BinaryExpression at Kotlin line 159");
    }
}
