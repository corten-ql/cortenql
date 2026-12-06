// Ported from core/shared/utils/src/test/kotlin/viaduct/utils/collections/MaskedSetTest.kt
use std::hash::{BuildHasher, RandomState};

use crate::masked_set::MaskedSet;

fn mk(values: &[i32]) -> MaskedSet<i32> {
    MaskedSet::new(values.iter().copied())
}
fn list(set: &MaskedSet<i32>) -> Vec<i32> {
    set.iter().copied().collect()
}

#[test]
fn size_and_emptiness() {
    assert!(mk(&[]).is_empty() && MaskedSet::<i32>::empty().is_empty());
    assert!(!mk(&[1]).is_empty());
    assert_eq!(2, mk(&[1, 1, 2, 1]).size());
    for (a, b, size) in [
        (&[1][..], &[][..], 0),
        (&[1], &[2], 0),
        (&[1, 2], &[3, 4], 0),
        (&[1], &[1], 1),
        (&[1, 2], &[2], 1),
    ] {
        let both = mk(a).intersect(&mk(b));
        assert_eq!((size, size == 0), (both.size(), both.is_empty()));
    }
    let twice: Vec<i32> = (1..=100).chain(1..=100).collect();
    assert_eq!(100, mk(&twice).size());
}

#[test]
fn intersection_keeps_the_order_of_the_receiver() {
    assert_eq!(Vec::<i32>::new(), list(&mk(&[])));
    assert_eq!(vec![1], list(&mk(&[1, 2]).intersect(&mk(&[1]))));
    assert_eq!(vec![1, 2, 3], list(&mk(&[1, 2, 3]).intersect(&mk(&[3, 2, 1]))));
    assert_eq!(vec![2, 3], list(&mk(&[1, 2, 3]).intersect(&mk(&[3, 2]))));
    assert_eq!(vec![1, 2, 3], list(&mk(&[1, 2, 3]).intersect(&mk(&[4, 3, 2, 1]))));
    assert_eq!(vec![2, 4], list(&mk(&[1, 2, 3, 4, 5]).intersect(&mk(&[2, 4]))));
    // Intersecting an already masked set.
    let masked = mk(&[1, 2, 3, 4]).intersect(&mk(&[2, 3, 4]));
    assert_eq!(vec![3], list(&masked.intersect(&mk(&[1, 3]))));
    assert!(!masked.contains(&1) && masked.contains(&2));
    assert_eq!(masked, masked.intersect(&masked));
}

#[test]
fn equality_ignores_how_a_set_was_built() {
    assert_eq!(mk(&[]), mk(&[1]).intersect(&mk(&[2])));
    assert_eq!(mk(&[1, 2]), mk(&[1, 2, 3, 4]).intersect(&mk(&[2, 1, 10])));
    let (left, right) = (mk(&[1, 2]), mk(&[1, 3]));
    assert_ne!(left, right);
    let (left, right) = (left.intersect(&mk(&[1, 3])), right.intersect(&mk(&[1, 2])));
    assert_eq!(left, right);
    let hasher = RandomState::new();
    assert_eq!(hasher.hash_one(&left), hasher.hash_one(&right));
}
