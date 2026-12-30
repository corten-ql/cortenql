// Ported from BuildExecutionPlanTest.kt, GetFilteredDeferUsageSetTest.kt, GetNewDeferMapTest.kt,
// EnsureIDTest.kt and ErrorAccumulatorTest.kt.
use std::sync::Arc;

use apollo_compiler::ast::Directive;
use apollo_compiler::Node;

use super::collect_fields_test::{describe_groups, field_in};
use super::plain_schema;
use crate::api::graphql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::runtime::execution::collect_fields::Collected;
use crate::runtime::execution::error_accumulator::ErrorAccumulator;
use crate::runtime::incremental::defer::{
    filtered_defer_usages, new_defer_map, Defer, DeferMap, DeferUsage, DeferUsageSet, DeliveryGroup, GroupIds,
};

/// The usage of a new directive.
pub fn usage(label: Option<&str>, parent: Option<&Arc<DeferUsage>>) -> Arc<DeferUsage> {
    let directive = Node::new(Directive::new(super::name("defer")));
    DeferUsage::new(Defer::new(label.map(str::to_owned), directive), parent.cloned())
}
/// A usage of the same directive at another object.
fn copy(usage: &Arc<DeferUsage>) -> Arc<DeferUsage> {
    DeferUsage::new(usage.defer.clone(), usage.parent.clone())
}

#[test]
fn filtered_usages() {
    let schema = plain_schema("type Query { a: Int }");
    let a = usage(Some("A"), None);
    let b = usage(Some("B"), Some(&a));
    let c = usage(Some("C"), Some(&b));
    let d = usage(Some("D"), Some(&usage(Some("X"), None)));
    let sibling = usage(Some("S"), Some(&a));
    let unlabeled = [usage(None, None), usage(None, None)];
    let moved = DeferUsage::new(b.defer.clone(), Some(d.clone()));
    let check = |usages: &[Option<&Arc<DeferUsage>>], expected: &[&Arc<DeferUsage>]| {
        let found = filtered_defer_usages(&field_in(&schema, "a", usages).occurrences);
        let expected: DeferUsageSet = expected.iter().map(|usage| (*usage).clone()).collect();
        assert_eq!(found, expected);
    };
    assert!(filtered_defer_usages(&[]).is_empty());
    check(&[None], &[]);
    check(&[Some(&a)], &[&a]);
    for usages in [[Some(&a), None, Some(&d)], [None, Some(&a), Some(&a)], [Some(&a), Some(&a), None]] {
        check(&usages, &[]);
    }
    check(&[Some(&a), Some(&a)], &[&a]);
    let further_down = copy(&a);
    check(&[Some(&a), Some(&further_down)], &[&a, &further_down]);
    check(&[Some(&unlabeled[0]), Some(&unlabeled[1])], &[&unlabeled[0], &unlabeled[1]]);
    // The outermost usage wins in any order, even if the one between is missing.
    for usages in [[&a, &b, &c], [&a, &c, &b], [&b, &a, &c], [&b, &c, &a], [&c, &a, &b], [&c, &b, &a], [&c, &a, &a]] {
        check(&usages.map(Some), &[&a]);
    }
    check(&[Some(&c)], &[&c]);
    check(&[Some(&b), Some(&sibling)], &[&b, &sibling]);
    check(&[Some(&b), Some(&moved)], &[&b, &moved]);
    check(&[Some(&b), Some(&d), Some(&a)], &[&a, &d]);
}

#[test]
fn execution_plan() {
    let schema = plain_schema("type Query { a: Int, b: Int, c: Int, d: Int }");
    let field = |key: &str, usages: &[Option<&Arc<DeferUsage>>]| field_in(&schema, key, usages);
    let (a, b, c) = (usage(Some("A"), None), usage(Some("B"), None), usage(Some("C"), None));

    assert_eq!(describe_groups(vec![], &[]), "");
    assert_eq!(describe_groups(vec![], &[&a]), "");
    let fields = vec![field("c", &[None]), field("a", &[None]), field("b", &[None])];
    assert_eq!(describe_groups(fields, &[]), "c,a,b");
    let fields = || {
        let shared = field("c", &[Some(&a), Some(&b)]);
        vec![field("a", &[Some(&a)]), field("b", &[Some(&b)]), shared, field("d", &[None])]
    };
    assert_eq!(describe_groups(fields(), &[]), "d | A:a | B:b | A+B:c");
    // Only fields of exactly the parent's usages are in the current group.
    assert_eq!(describe_groups(fields(), &[&b, &a]), "c | A:a | B:b | :d");
    let more = vec![field("a", &[Some(&a), Some(&b), Some(&c)])];
    assert_eq!(describe_groups(more, &[&a, &b]), " | A+B+C:a");
    let fields = vec![field("d", &[Some(&a)]), field("c", &[None]), field("b", &[Some(&a)]), field("a", &[None])];
    assert_eq!(describe_groups(fields, &[]), "c,a | A:d,b");
    // The order and number of occurrences do not matter.
    let fields = vec![field("a", &[Some(&a), Some(&b)]), field("b", &[Some(&b), Some(&a), Some(&a)])];
    assert_eq!(describe_groups(fields, &[]), " | A+B:a,b");
    let further_down = copy(&a);
    let fields = vec![field("a", &[Some(&a)]), field("b", &[Some(&further_down)])];
    assert_eq!(describe_groups(fields, &[]), " | A:a | A:b");
    let inner = usage(Some("I"), Some(&a));
    let innermost = usage(Some("J"), Some(&inner));
    let fields =
        vec![field("a", &[Some(&a)]), field("b", &[Some(&inner), Some(&a)]), field("c", &[Some(&a), Some(&innermost)])];
    assert_eq!(describe_groups(fields, &[]), " | A:a,b,c");
    let fields = vec![field("a", &[Some(&inner), Some(&a)]), field("b", &[Some(&inner)])];
    assert_eq!(describe_groups(fields, &[&a]), "a | A/I:b");
    let (x, y) = (usage(None, None), usage(None, None));
    let fields = vec![field("a", &[Some(&x)]), field("b", &[Some(&y)])];
    assert_eq!(describe_groups(fields, &[]), " | _:a | _:b");
}

#[test]
fn requires_execution_plan() {
    let schema = plain_schema("type Query { a: Int }");
    let a = usage(Some("A"), None);
    let collected = |usage: Option<&Arc<DeferUsage>>, new: Vec<Arc<DeferUsage>>| {
        let field = field_in(&schema, "a", &[usage]);
        Collected::new([(field.field().result_key.clone(), field)].into_iter().collect(), new, None)
    };
    let none = Default::default();
    assert!(!collected(None, vec![]).requires_execution_plan(&none));
    assert!(collected(None, vec![]).requires_execution_plan(&[a.clone()].into_iter().collect()));
    assert!(collected(Some(&a), vec![]).requires_execution_plan(&none));
    assert!(collected(None, vec![a.clone()]).requires_execution_plan(&none));
}

#[test]
fn defer_map() {
    let parent = usage(Some("parent"), None);
    let child = usage(Some("child"), Some(&parent));
    let grandchild = usage(None, Some(&child));
    let root = ResultPath::root();
    let path = root.segment("items").segment(2);

    let groups = new_defer_map(std::slice::from_ref(&parent), &root, &DeferMap::default());
    assert!(Arc::ptr_eq(&groups, &new_defer_map(&[], &path, &groups)));
    let more = new_defer_map(&[child.clone(), grandchild.clone()], &path, &groups);
    assert_eq!((groups.len(), more.len()), (1, 3));
    assert!(Arc::ptr_eq(&more[&parent], &groups[&parent]));
    assert!(Arc::ptr_eq(more[&child].parent.as_ref().unwrap(), &more[&parent]));
    assert!(Arc::ptr_eq(more[&grandchild].parent.as_ref().unwrap(), &more[&child]));
    assert!(more[&parent].parent.is_none());
    assert_eq!((&more[&parent].path, &more[&child].path), (&root, &path));
    assert_eq!((more[&child].label.as_deref(), more[&grandchild].label.as_deref()), (Some("child"), None));

    // The same usage at another path, or again at the same one, gets a new group.
    let again = new_defer_map(std::slice::from_ref(&parent), &root, &groups);
    assert!(!Arc::ptr_eq(&again[&parent], &groups[&parent]));
}

#[test]
fn group_ids() {
    let group = || Arc::new(DeliveryGroup { path: ResultPath::root(), label: None, parent: None });
    let ids = GroupIds::default();
    let (first, second) = (group(), group());
    assert_eq!([&first, &second, &first, &second].map(|group| ids.ensure(group)), ["0", "1", "0", "1"]);
    assert_eq!(ids.ensure(&group()), "2");
    assert_eq!(GroupIds::default().ensure(&second), "0");
}

#[test]
fn error_accumulator() {
    let error = |message: &str, path: &[&str]| GraphQLError {
        path: Some(path.iter().copied().collect()),
        ..GraphQLError::new(message)
    };
    let errors = ErrorAccumulator::default();
    assert!(errors.is_empty());
    errors.add_all([error("y", &["y"]), error("ab", &["a", "b"]), error("a", &["a"])]);
    // Only the first error of a path is kept.
    errors.add(error("again", &["y"]));
    assert!(!errors.is_empty());
    let messages: Vec<_> = errors.to_vec().into_iter().map(|error| error.message).collect();
    assert_eq!(messages, ["a", "ab", "y"]);
}
