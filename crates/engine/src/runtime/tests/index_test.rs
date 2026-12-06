// Ported from IndexTest.kt. Its tests of query plans are in query_plan_test.rs.
use crate::runtime::index::Index;

#[test]
fn lookups() {
    let empty = Index::<&str, i32>::default();
    assert_eq!(None, empty.get(&"missing"));
    let (one, two) = (Index::single("one", 1), Index::single("two", 2));
    let both = one.merge(&two);
    assert_eq!((Some(&1), Some(&2), None), (both.get(&"one"), both.get(&"two"), both.get(&"three")));
    assert_eq!((None, Some(&1)), (one.get(&"two"), one.merge(&empty).get(&"one")));
    assert_eq!(Some(&1), empty.merge(&one).get(&"one"));
}

#[test]
fn overrides_win_at_any_depth() {
    let [a, b, c] = [1, 2, 3].map(|value| Index::single("key", value));
    assert_eq!(Some(&2), a.merge(&b).get(&"key"));
    assert_eq!(Some(&3), a.merge(&b).merge(&c).get(&"key"));
    assert_eq!(Some(&3), a.merge(&b.merge(&c)).get(&"key"));
    assert_eq!(Some(&1), c.merge(&b).merge(&a).get(&"key"));
}

/// Neither the lookup nor dropping the index may overflow the stack.
#[test]
fn many_entries() {
    let mut index = Index::default();
    (0..200_000).for_each(|i| index.add(&Index::single(i, i)));
    assert_eq!(Some(&0), index.get(&0));
    assert_eq!(Some(&199_999), index.get(&199_999));
    let reversed = (0..200_000).fold(Index::default(), |all, i| Index::single(i, i).merge(&all));
    assert_eq!(Some(&7), reversed.get(&7));
}
