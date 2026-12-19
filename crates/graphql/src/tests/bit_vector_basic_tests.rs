// Ported from BitVectorBasicTests.kt and BitVectorErrorTests.kt in
// core/shared/utils/src/test/kotlin/viaduct/utils/collections. The hand-written cases are
// replaced by a comparison with a Vec<bool> model at every word boundary.
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::bit_vector::{BitVector, Builder};

const SIZES: [usize; 14] = [0, 1, 2, 3, 62, 63, 64, 65, 66, 127, 128, 129, 192, 200];

/// A small deterministic generator (xorshift).
pub(crate) struct Rng(pub u64);
impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn random(size: usize, rng: &mut Rng) -> (BitVector, Vec<bool>) {
    let model: Vec<bool> = (0..size).map(|_| rng.next() % 2 == 1).collect();
    let mut v = BitVector::new(size as i32);
    for (i, _) in model.iter().enumerate().filter(|(_, b)| **b) {
        v.set(i);
    }
    v.check_invariants();
    (v, model)
}
fn bits(v: &BitVector) -> Vec<bool> {
    v.indices().map(|i| v.get(i)).collect()
}

#[test]
fn size_and_initial_value() {
    for size in SIZES {
        let (zeros, ones) = (BitVector::new(size as i32), BitVector::new(-(size as i32)));
        assert_eq!((size, size), (zeros.size(), ones.size()));
        assert_eq!(vec![false; size], bits(&zeros));
        assert_eq!(vec![true; size], bits(&ones));
        zeros.check_invariants();
        ones.check_invariants();
    }
    assert_eq!(1_010_001_000, BitVector::new(1_010_001_000).size());
}

#[test]
fn operations_match_a_boolean_model() {
    let mut rng = Rng(42);
    for size in SIZES {
        for _ in 0..8 {
            let (v, model) = random(size, &mut rng);
            assert_eq!(model, bits(&v));
            for (idx, count) in (0..=size).flat_map(|i| (0..=64.min(size - i)).map(move |c| (i, c))) {
                let expected = (0..count).fold(0u64, |acc, k| acc | (model[idx + k] as u64) << k);
                assert_eq!(expected, v.get_bits(idx, count), "size={size} idx={idx} count={count}");
            }
            let mut inverted = v.clone();
            inverted.invert().check_invariants();
            assert_eq!(model.iter().map(|b| !b).collect::<Vec<_>>(), bits(&inverted));
            let shifted = v.lsr();
            shifted.check_invariants();
            assert_eq!(model.iter().skip(1).copied().collect::<Vec<_>>(), bits(&shifted));
            let text: String = model.iter().rev().map(|b| if *b { '1' } else { '0' }).collect();
            assert_eq!(text, v.to_string());
        }
    }
}

#[test]
fn clear_only_affects_its_bit() {
    for size in SIZES {
        for i in 0..size {
            let mut v = BitVector::new(-(size as i32));
            v.clear(i);
            v.check_invariants();
            let mut expected = vec![true; size];
            expected[i] = false;
            assert_eq!(expected, bits(&v));
        }
    }
}

#[test]
fn builder_concatenates_groups() {
    let mut rng = Rng(7);
    for _ in 0..200 {
        let mut builder = Builder::new();
        let mut model = Vec::new();
        for _ in 0..rng.next() % 12 {
            let (value, count) = (rng.next(), (rng.next() % 65) as usize);
            builder = builder.add(value, count);
            model.extend((0..count).map(|k| value >> k & 1 == 1));
        }
        let v = builder.build();
        v.check_invariants();
        assert_eq!(model, bits(&v));
    }
}

#[test]
fn invalid_arguments_panic() {
    let fails = |body: &dyn Fn()| assert!(catch_unwind(AssertUnwindSafe(body)).is_err());
    for size in [0usize, 1, 64, 65, 128] {
        let v = BitVector::new(size as i32);
        fails(&|| {
            let _ = v.get(size);
        });
        fails(&|| {
            let _ = v.clone().set(size).size();
        });
        fails(&|| {
            let _ = v.clone().clear(size).size();
        });
        fails(&|| {
            let _ = v.get_bits(size, 1);
        });
        assert_eq!(0, v.get_bits(size, 0));
    }
    fails(&|| {
        let _ = BitVector::new(128).get_bits(0, 65);
    });
    fails(&|| {
        let _ = Builder::new().add(0, 65);
    });
}
