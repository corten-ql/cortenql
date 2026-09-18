// Ported from MemoizeTest.kt and IdentityMemoizationTest.kt in
// core/shared/utils/src/test/kotlin/viaduct/utils/memoize
use std::cell::Cell;
use std::sync::Arc;

use crate::identity_keys::{IdentityPair, IdentitySeptuple, IdentityTriple};
use crate::memoize::{memoize, memoize_by, try_memoize_by, MemoCache};

#[test]
fn computes_once_per_argument_tuple() {
    let calls = Cell::new(0);
    let f = memoize(|(a, b): (i32, i32)| {
        calls.set(calls.get() + 1);
        a - b
    });
    assert_eq!([1, 1, -1], [f((2, 1)), f((2, 1)), f((1, 2))]);
    assert_eq!(2, calls.get());
}

#[test]
fn a_key_mapper_decides_what_is_shared_and_caches_can_be_reused() {
    let cache = MemoCache::new();
    let first = memoize_by(&cache, |s: &&str| s.len(), |s| s.to_owned());
    assert_eq!(["ab", "ab", "abc"], [first("ab"), first("xy"), first("abc")].each_ref().map(|s| s.as_str()));
    let second = memoize_by(&cache, |s: &&str| s.len(), |_| unreachable!());
    assert_eq!("ab", second("zz"));
    assert_eq!(2, cache.len());
}

#[test]
fn a_memoized_function_may_recurse() {
    fn fib(cache: &MemoCache<u64, u64>, n: u64) -> u64 {
        cache.get_or_put(n, || if n < 2 { n } else { fib(cache, n - 1) + fib(cache, n - 2) })
    }
    assert_eq!(12_586_269_025, fib(&MemoCache::new(), 50));
}

#[test]
fn failed_computations_are_retried() {
    let calls = Cell::new(0);
    let f = try_memoize_by(MemoCache::new(), |_: &()| 0, |()| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { Err("first") } else { Ok(calls.get()) }
    });
    assert_eq!([Err("first"), Ok(2), Ok(2)], [f(()), f(()), f(())]);
}

#[test]
fn identity_keys_distinguish_equal_instances_and_argument_order() {
    let (a, b) = (Arc::new("same".to_owned()), Arc::new("same".to_owned()));
    let pair = |x: &Arc<String>, y: &Arc<String>| IdentityPair::new(x.clone(), y.clone());
    assert_eq!(pair(&a, &b), pair(&a, &b));
    assert_ne!(pair(&a, &b), pair(&b, &a));
    assert_ne!(pair(&a, &a), pair(&a, &b));

    let cache = MemoCache::new();
    let count = Cell::new(0);
    let f = memoize_by(&cache, |(x, y): &(Arc<String>, Arc<String>)| pair(x, y), |_| {
        count.set(count.get() + 1);
        count.get()
    });
    let results = [
        f((a.clone(), b.clone())),
        f((a.clone(), b.clone())),
        f((b.clone(), a.clone())),
        f((a.clone(), a.clone())),
    ];
    assert_eq!([1, 1, 2, 3], results);
}

#[test]
fn every_component_takes_part_in_identity() {
    let (a, b) = (Arc::new(1), Arc::new(1));
    let t = |third: Option<&Arc<i32>>| IdentityTriple::new(a.clone(), a.clone(), third.cloned());
    assert_eq!(t(None), t(None));
    assert_ne!(t(None), t(Some(&a)));
    assert_ne!(t(Some(&a)), t(Some(&b)));
    let s = |i: usize| {
        let pick = |k| if k == i { b.clone() } else { a.clone() };
        IdentitySeptuple::new(pick(0), pick(1), pick(2), pick(3), pick(4), pick(5), pick(6))
    };
    for i in 0..7 {
        assert_eq!(s(i), s(i));
        assert_ne!(s(i), s(7));
    }
}
