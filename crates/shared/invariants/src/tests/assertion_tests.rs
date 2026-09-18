// Ported from core/shared/invariants/src/test/kotlin/viaduct/invariants/AssertionTests.kt
//
// Not ported: the half of testIsInstanceOf* that distinguishes boxed from primitive
// JVM classes, and checks against supertypes such as Number. Rust has neither.
use std::panic::{catch_unwind, AssertUnwindSafe};

use vd_shared_errors::throwable::{CancellationException, MessageException, Throwable};

use crate::failure_collector::{Failure, FailureCollector, TypedAny};

fn messages(subject: &FailureCollector) -> Vec<&str> {
    subject.iter().map(|f| f.message.as_str()).collect()
}
fn details(subject: &FailureCollector, message: &str) -> String {
    let failure = subject.iter().find(|f| f.message == message).expect(message);
    failure.details.clone().expect("details")
}
fn f(context: &str, message: &str, details: Option<&str>) -> Failure {
    Failure::new(context, message, details.map(str::to_owned))
}

#[test]
fn is_true_and_is_false_tests() {
    let mut subject = FailureCollector::new();
    assert!(subject.is_true(true, "T1"));
    assert!(!subject.is_true(false, "T2"));
    assert!(!subject.is_false(true, "T3"));
    assert!(subject.is_false(false, "T4"));
    assert_eq!(vec![&f("", "T2", None), &f("", "T3", None)], subject.iter().collect::<Vec<_>>());
}

#[test]
fn is_same_instance_as_tests() {
    let mut subject = FailureCollector::new();
    let (a, b) = (f("c", "m", Some("d")), f("c", "m", Some("d")));
    subject.is_same_instance_as(&a, &a, "T1");
    subject.is_same_instance_as(&a, &b, "T4");
    assert_eq!(vec!["T4"], messages(&subject));
    assert!(details(&subject, "T4").contains("is not same instance as"));
}

#[test]
fn test_is_not_same_instance_as() {
    let mut subject = FailureCollector::new();
    let (o, p) = ("o".to_owned(), "o".to_owned());
    subject.is_not_same_instance_as(Some(&o), Some(&o), "f0");
    subject.is_not_same_instance_as(None::<&String>, None, "f1");
    subject.is_not_same_instance_as(Some(&o), None, "f2");
    subject.is_not_same_instance_as(None, Some(&o), "f3");
    subject.is_not_same_instance_as(Some(&o), Some(&p), "f4");
    assert_eq!(vec!["f0", "f1"], messages(&subject));
}

#[test]
fn is_equal_to_tests() {
    let mut subject = FailureCollector::new();
    subject.is_equal_to(None::<&str>, None, "N1");
    subject.is_equal_to(None, Some("s"), "N2");
    subject.is_equal_to(Some("s"), None, "N3");
    subject.is_equal_to("hi", "hi", "T4");
    subject.is_equal_to("hi", "there", "T5");
    subject.is_equal_to(f("c", "m", None), f("c", "m", Some("d")), "T6");
    subject.is_equal_to(f("c", "m", Some("d")), f("c", "m", Some("d")), "T7");
    assert_eq!(vec!["N2", "N3", "T5", "T6"], messages(&subject));
    assert_eq!("expected was null and actual was s", details(&subject, "N2"));
    assert_eq!("actual was null and expected was s", details(&subject, "N3"));
    assert_eq!("hi (expected) is not equal to there (actual)", details(&subject, "T5"));
}

#[test]
fn is_not_equal_to_tests() {
    let mut subject = FailureCollector::new();
    subject.is_not_equal_to(None::<&str>, None, "N1");
    subject.is_not_equal_to(None, Some("s"), "N2");
    subject.is_not_equal_to("hi", "hi", "T4");
    subject.is_not_equal_to("hi", "there", "T5");
    subject.is_not_equal_to(f("c", "m", None), f("c", "m", Some("d")), "T6");
    subject.is_not_equal_to(f("c", "m", Some("d")), f("c", "m", Some("d")), "T7");
    assert_eq!(vec!["N1", "T4", "T7"], messages(&subject));
    assert_eq!("actual and expected were both null", details(&subject, "N1"));
}

#[test]
fn is_null_and_is_not_null_tests() {
    let mut subject = FailureCollector::new();
    subject.is_null(None::<&i32>, "T0");
    subject.is_null(Some(&1), "T1");
    subject.is_not_null(None::<&i32>, "T2");
    subject.is_not_null(Some(&1), "T3");
    assert_eq!(vec!["T1", "T2"], messages(&subject));
    assert_eq!("1 was not null", details(&subject, "T1"));
}

#[test]
fn is_empty_and_is_not_empty_tests() {
    let mut subject = FailureCollector::new();
    let none: [&str; 0] = [];
    subject.is_empty(&none[..], "T1");
    subject.is_empty(&["Howdy"][..], "T2");
    subject.is_empty("", "T4");
    subject.is_empty("a", "T5");
    assert_eq!(vec!["T2", "T5"], messages(&subject));
    assert_eq!("[a] is not empty", details(&subject, "T5"));

    let mut subject = FailureCollector::new();
    subject.is_not_empty(&none[..], "T1");
    subject.is_not_empty(&["Howdy"][..], "T2");
    subject.is_not_empty("", "T4");
    subject.is_not_empty("a", "T5");
    assert_eq!(vec!["T1", "T4"], messages(&subject));
}

#[test]
fn contains_tests() {
    let mut subject = FailureCollector::new();
    subject.contains(&None::<&str>, &[], "T1");
    subject.contains(&None::<&str>, &[None], "T2");
    subject.contains(&None, &[Some("a"), Some("b")], "T3");
    subject.contains(&1.0, &[2.0, 1.0], "T4");
    subject.contains(&'a', &['m', 'n', 'a', 'o'], "T5");
    subject.contains(&'z', &['m', 'n', 'a', 'o'], "T6");
    subject.contains(&None, &[Some("alpha"), None, Some("gamma")], "T7");
    assert_eq!(vec!["T1", "T3", "T6"], messages(&subject));
}

#[test]
fn contained_by_tests() {
    let mut subject = FailureCollector::new();
    assert!(subject.contained_by(&["a", "b"], &"b", "T1"));
    assert!(!subject.contained_by(&["a", "b"], &"z", "T2"));
    assert!(subject.contained_by(&[None::<&str>], &None, "T3"));
    assert_eq!(vec!["T2"], messages(&subject));
    assert_eq!("z is not contained by [a, b]", details(&subject, "T2"));
}

#[test]
fn failure_report_tests() {
    FailureCollector::new().assert_empty("\n");

    let mut subject = FailureCollector::new();
    subject.is_true(false, "T1");
    subject.contained_by(&[1], &2, "T2");
    assert_eq!(
        vec!["T1\n", "T2\n    2 is not contained by [1]\n"],
        subject.to_list_of_errors()
    );
    let message = |body: &dyn Fn()| {
        let payload = catch_unwind(AssertUnwindSafe(body)).unwrap_err();
        payload.downcast_ref::<String>().unwrap().clone()
    };
    assert_eq!("T1 | T2 (2 is not contained by [1])", message(&|| subject.assert_empty(" | ")));
    assert_eq!(
        "Failures:\nT1\nT2\n    2 is not contained by [1]\n",
        message(&|| subject.assert_empty_multiline("Failures:\n"))
    );
}

#[test]
fn is_in_order_tests() {
    let mut subject = FailureCollector::new();
    subject.is_in_order::<&str>(&[], "T1");
    subject.is_in_order(&["a"], "T2");
    subject.is_in_order(&[1, 2], "T3");
    subject.is_in_order(&[2.0, 1.0], "T4");
    subject.is_in_order(&['m', 'n', 'a', 'o'], "T5");
    subject.is_in_order(&["alpha", "beta", "gamma", "delta"], "T6");
    assert_eq!(vec!["T4", "T5", "T6"], messages(&subject));
    assert_eq!("gamma is not less than delta", details(&subject, "T6"));
}

#[test]
fn contains_no_duplicates_tests() {
    let mut subject = FailureCollector::new();
    subject.contains_no_duplicates::<&str>(&[], "T1");
    subject.contains_no_duplicates(&[1, 2], "T3");
    subject.contains_no_duplicates(&['m', 'm'], "T5");
    subject.contains_no_duplicates(&["c", "a", "b", "a", "b", "c"], "T7");
    subject.contains_no_duplicates(&["c", "c", "c"], "T8");
    assert_eq!(vec!["T5", "T7", "T8"], messages(&subject));
    assert_eq!("Duplicate elements: c, c", details(&subject, "T8"));
}

#[test]
fn contains_exactly_good_tests() {
    let mut subject = FailureCollector::new();
    let cases: [(&[&str], &[&str]); 7] = [
        (&[], &[]),
        (&["a"], &["a"]),
        (&["a", "b"], &["a", "b"]),
        (&["a", "b"], &["b", "a"]),
        (&["a", "a", "b"], &["a", "a", "b"]),
        (&["a", "a", "b"], &["a", "b", "a"]),
        (&["a", "a", "b"], &["b", "a", "a"]),
    ];
    for (expected, actual) in cases {
        subject.contains_exactly_elements_in(expected, actual, "f");
    }
    subject.assert_empty_multiline("containsExactly should be empty");
}

#[test]
fn contains_exactly_failing_tests() {
    let cases: [(&[&str], &[&str]); 27] = [
        // containsExactlyUnequalSizeTests
        (&[], &["a"]),
        (&[], &["a", "b"]),
        (&[], &["a", "b", "c"]),
        (&["a"], &[]),
        (&["a", "b"], &[]),
        (&["a", "b", "c"], &[]),
        (&["a"], &["a", "a"]),
        (&["a"], &["a", "b"]),
        (&["a"], &["a", "b", "c", "a"]),
        (&["a", "a"], &["a"]),
        (&["a", "b"], &["a"]),
        (&["a", "b", "c"], &["a"]),
        (&["a", "a", "b", "c"], &["a", "b", "c"]),
        (&["a", "b", "c"], &["a", "b", "c", "a"]),
        // containsExactlyInexactContentTests
        (&["a"], &["b"]),
        (&["a", "b"], &["a", "c"]),
        (&["a", "b"], &["c", "a"]),
        (&["a", "b", "c"], &["a", "b", "C"]),
        (&["a", "b", "c"], &["a", "C", "b"]),
        (&["a", "b", "c"], &["b", "a", "C"]),
        (&["a", "b", "c"], &["C", "a", "b"]),
        (&["a", "b", "c"], &["C", "b", "a"]),
        (&["a", "a", "c"], &["a", "b", "C"]),
        (&["a", "a", "c"], &["a", "C", "b"]),
        (&["a", "a", "c"], &["C", "a", "b"]),
        (&["a", "a", "c"], &["C", "b", "a"]),
        (&["a", "b", "c"], &["e", "f", "g"]),
    ];
    for (expected, actual) in cases {
        let mut subject = FailureCollector::new();
        assert!(!subject.contains_exactly_elements_in(expected, actual, "f"), "{expected:?}");
        assert_eq!(1, subject.size());
    }
}

#[test]
fn contains_at_least_and_at_most_tests() {
    let pass: [(&[i32], &[i32]); 8] = [
        (&[], &[]),
        (&[], &[1]),
        (&[1], &[1]),
        (&[1], &[2, 1]),
        (&[1, 1], &[1, 2, 1]),
        (&[1, 1], &[1, 1, 1]),
        (&[3, 1], &[1, 2, 3]),
        (&[1, 1, 2, 3], &[1, 1, 2, 3, 4, 5]),
    ];
    let fail: [(&[i32], &[i32]); 5] = [
        (&[1], &[]),
        (&[2], &[1]),
        (&[3], &[1, 2]),
        (&[1, 2, 1, 4], &[2, 1, 1, 3]),
        (&[1, 2, 3, 4, 5], &[1, 2]),
    ];
    let mut subject = FailureCollector::new();
    for (small, large) in pass {
        assert!(subject.contains_at_least_elements_in(small, large, "least"));
        assert!(subject.contains_at_most_elements_in(large, small, "most"));
    }
    for (small, large) in fail {
        assert!(!subject.contains_at_least_elements_in(small, large, "least"));
        assert!(!subject.contains_at_most_elements_in(large, small, "most"));
    }
    assert_eq!(10, subject.size());
}

#[test]
fn does_throw_tests() {
    let mut subject = FailureCollector::new();
    subject.does_throw::<MessageException>("f0", || Err(Throwable::message("foo")));
    subject.does_throw::<MessageException>("f1", || Err(CancellationException::new("bar").into()));
    subject.does_throw::<MessageException>("f2", || Ok(()));
    assert_eq!(vec!["f1", "f2"], messages(&subject));
    assert!(details(&subject, "f1").ends_with("but got CancellationException."));
    assert!(details(&subject, "f2").ends_with("but no exception was thrown."));
}

#[test]
fn does_not_throw_tests() {
    let mut subject = FailureCollector::new();
    let mut seen = None;
    subject.does_not_throw("IGNORE", || Ok(1)).if_no_throw(|v| seen = Some(v));
    assert_eq!(Some(1), seen);
    subject
        .does_not_throw::<()>("f0", || Err(Throwable::message("npe")))
        .if_no_throw(|_| panic!("Does not throw called its consumer."));
    assert_eq!(vec!["f0"], messages(&subject));
    assert!(details(&subject, "f0").starts_with("MessageException: npe"));
}

#[test]
fn is_instance_of_tests() {
    let mut subject = FailureCollector::new();
    let some = |v: &'static dyn TypedAny| Some(v);
    subject.is_instance_of::<bool>(some(&true), "p0");
    subject.is_instance_of::<i32>(some(&1i32), "p1");
    subject.is_instance_of::<&str>(some(&"a"), "p2");
    subject.is_instance_of::<String>(None, "p3");
    subject.is_instance_of::<Option<i32>>(None, "p4");
    assert!(subject.has_no_failures());
    subject.is_instance_of::<bool>(None, "f0");
    subject.is_instance_of::<i64>(None, "f1");
    subject.is_instance_of::<i32>(some(&"a"), "f2");
    assert_eq!(vec!["f0", "f1", "f2"], messages(&subject));
    assert_eq!("Null passed for primitive type bool", details(&subject, "f0"));
    assert_eq!("Expected instance of i32 but got &str", details(&subject, "f2"));
}
