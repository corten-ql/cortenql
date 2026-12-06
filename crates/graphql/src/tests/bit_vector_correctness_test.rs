// Ported from core/shared/utils/src/test/kotlin/viaduct/utils/collections/BitVectorCorrectnessTest.kt
use std::hash::{BuildHasher, RandomState};

use crate::bit_vector::BitVector;
use crate::tests::bit_vector_basic_tests::Rng;

#[test]
fn equals_and_hash_at_boundary_sizes_with_random_patterns() {
    let (mut rng, hasher) = (Rng(42), RandomState::new());
    for size in [1usize, 63, 64, 65, 127, 128, 129, 192, 256] {
        let mut v1 = BitVector::new(size as i32);
        for i in 0..size {
            if rng.next() % 2 == 1 {
                v1.set(i);
            }
        }
        let mut v2 = v1.clone();
        assert_eq!(v1, v2);
        assert_eq!(hasher.hash_one(&v1), hasher.hash_one(&v2));
        if v1.get(0) {
            v2.clear(0);
        } else {
            v2.set(0);
        }
        assert_ne!(v1, v2);
    }
    assert_ne!(BitVector::new(64), BitVector::new(65));
}

#[test]
fn get_bits_spanning_words() {
    let v = BitVector::new(-128);
    for idx in [0, 64, 1, 32, 63] {
        assert_eq!(u64::MAX, v.get_bits(idx, 64));
    }
    let mut v = BitVector::new(192);
    for i in 64..192 {
        v.set(i);
    }
    assert_eq!(0, v.get_bits(0, 64));
    assert_eq!(u64::MAX, v.get_bits(64, 64));
    assert_eq!(u64::MAX, v.get_bits(128, 64));
    assert_eq!(u64::MAX << 32, v.get_bits(32, 64));
    assert_eq!(u64::MAX, v.get_bits(96, 64));
}
