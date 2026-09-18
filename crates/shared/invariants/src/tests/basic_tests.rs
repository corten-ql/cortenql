// Ported from core/shared/invariants/src/test/kotlin/viaduct/invariants/BasicTests.kt
use crate::failure_collector::FailureCollector;

fn messages(subject: &FailureCollector) -> Vec<&str> {
    subject.iter().map(|f| f.message.as_str()).collect()
}
fn contexts(subject: &FailureCollector) -> Vec<&str> {
    subject.iter().map(|f| f.context.as_str()).collect()
}

#[test]
fn basic_test() {
    let mut subject = FailureCollector::new();
    subject.assert_empty_multiline("Invariant Checker was not empty");
    for i in 1..=10 {
        subject.add_failure(None, format!("f{i}"));
        assert_eq!(i, subject.size());
    }
    assert_eq!(
        vec!["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10"],
        messages(&subject)
    );
}

#[test]
fn no_context_test() {
    let mut subject = FailureCollector::new();
    subject.add_failure(None, "msg");
    assert_eq!(vec![""], contexts(&subject));
}

#[test]
fn context_test() {
    let mut subject = FailureCollector::new();
    subject.push_context("c1");
    subject.add_failure(None, "m1");
    subject.push_context("c2");
    subject.add_failure(None, "m2");
    subject.pop_context();
    subject.add_failure(None, "m3");
    subject.push_context("c3");
    subject.add_failure(None, "m4");
    subject.pop_context();
    subject.add_failure(None, "m5");
    subject.pop_context();
    subject.add_failure(None, "m6");
    assert_eq!(vec!["m1", "m2", "m3", "m4", "m5", "m6"], messages(&subject));
    assert_eq!(vec!["c1", "c1.c2", "c1", "c1.c3", "c1", ""], contexts(&subject));
}

#[test]
fn with_context_test() {
    let mut subject = FailureCollector::new();
    subject.with_context("c1", |s| s.add_failure(None, "msg"));
    subject.with_context("c2", |s| s.add_failure(None, "msg"));
    assert_eq!(vec!["c1", "c2"], contexts(&subject));
}

#[test]
fn label_tests() {
    let mut subject = FailureCollector::new();
    for m in ["L1", "L-2", "L3: additional explanation"] {
        subject.add_failure(None, m);
    }
    let labels: Vec<&str> = subject.iter().map(|f| f.label()).collect();
    assert_eq!(vec!["L1", "L-2", "L3"], labels);
}
