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

/// The large index builds its hash map once, and not once for each small one.
#[test]
fn layers() {
    let [a, b, c] = [1, 2, 3].map(|value| Index::single("key", value));
    assert_eq!(Some(&3), a.layer(&b).layer(&c).get(&"key"));
    assert_eq!(Some(&2), a.layer(&b).layer(&Index::default()).get(&"key"));
    assert_eq!(Some(&2), a.layer(&b).merge(&Index::single("other", 4)).get(&"key"));
    assert_eq!(None, a.layer(&b).get(&"other"));

    let mut large = Index::default();
    (0..100_000).for_each(|i| large.add(&Index::single(i, i)));
    let start = std::time::Instant::now();
    for i in 100_000..110_000 {
        let both = large.layer(&Index::single(i, i));
        assert_eq!((Some(&i), Some(&7), None), (both.get(&i), both.get(&7), both.get(&200_000)));
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10), "{:?}", start.elapsed());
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
