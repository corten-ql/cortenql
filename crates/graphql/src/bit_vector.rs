//! A fixed-size bit set, and a builder that assembles one from groups of bits.
//!
//! [`BitVector`] is the mask behind `masked_set::MaskedSet`, which marks the excluded values of a shared set
//! with it. Nothing else in the crate depends on this module.
// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/BitVector.kt
use std::fmt;
use std::ops::Range;

/// A fixed-size bit set. Out-of-range indices panic, where upstream throws.
///
/// Unused bits of the last word are always zero, which equality and hashing rely on.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct BitVector {
    size: usize,
    words: Vec<u64>,
}

/// The number of 64-bit words needed for `size` bits.
fn word_count(size: usize) -> usize {
    size.div_ceil(64)
}
/// The lowest `count` bits. `count` may be 64.
fn low_bits(count: usize) -> u64 {
    if count >= 64 {
        u64::MAX
    } else {
        (1 << count) - 1
    }
}

impl BitVector {
    /// The size is the absolute value of `v_size`. A negative value starts with every bit
    /// set, otherwise every bit is clear.
    pub fn new(v_size: i32) -> Self {
        let size = v_size.unsigned_abs() as usize;
        let fill = if v_size < 0 { u64::MAX } else { 0 };
        let mut v = Self { size, words: vec![fill; word_count(size)] };
        v.clear_unused();
        v
    }

    /// The number of bits, fixed when the vector was created.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Zeroes the bits of the last word that lie beyond `size`. Does nothing when the size is a multiple of 64.
    fn clear_unused(&mut self) {
        let used = self.size % 64;
        if used != 0 {
            *self.words.last_mut().expect("a non-empty vector has words") &= low_bits(used);
        }
    }

    /// Panics unless `idx` is a valid bit index.
    #[track_caller]
    fn check(&self, idx: usize) {
        assert!(idx < self.size, "index out of bounds: {idx}");
    }

    /// Whether bit `idx` is set. Panics when `idx` is not below [`size`](Self::size).
    #[track_caller]
    pub fn get(&self, idx: usize) -> bool {
        self.check(idx);
        self.words[idx / 64] >> (idx % 64) & 1 == 1
    }

    /// Up to 64 bits starting at `idx`, in the low bits of the result.
    ///
    /// Bit `idx` becomes bit 0. Panics when `count` is above 64 or the range ends beyond the vector.
    #[track_caller]
    pub fn get_bits(&self, idx: usize, count: usize) -> u64 {
        assert!(idx + count <= self.size, "index out of bounds: {idx}+{count}");
        assert!(count <= 64, "bad count: {count}");
        if count == 0 {
            return 0;
        }
        let (word, offset) = (idx / 64, idx % 64);
        let mut result = self.words[word] >> offset;
        if offset + count > 64 {
            result |= self.words[word + 1] << (64 - offset);
        }
        result & low_bits(count)
    }

    /// Sets bit `idx` to one and returns `self` for chaining. Panics when `idx` is out of range.
    #[track_caller]
    pub fn set(&mut self, idx: usize) -> &mut Self {
        self.check(idx);
        self.words[idx / 64] |= 1 << (idx % 64);
        self
    }

    /// Sets bit `idx` to zero and returns `self` for chaining. Panics when `idx` is out of range.
    #[track_caller]
    pub fn clear(&mut self, idx: usize) -> &mut Self {
        self.check(idx);
        self.words[idx / 64] &= !(1 << (idx % 64));
        self
    }

    /// Flips every bit in place and returns `self` for chaining.
    pub fn invert(&mut self) -> &mut Self {
        for word in &mut self.words {
            *word = !*word;
        }
        if self.size > 0 {
            self.clear_unused();
        }
        self
    }

    /// A copy without bit 0, shifted down by one.
    ///
    /// The result is one bit shorter. An empty vector gives an empty vector.
    pub fn lsr(&self) -> Self {
        if self.size == 0 {
            return self.clone();
        }
        let size = self.size - 1;
        let words = (0..word_count(size))
            .map(|i| self.words[i] >> 1 | self.words.get(i + 1).map_or(0, |next| next << 63))
            .collect();
        Self { size, words }
    }

    /// The valid bit indices, `0..size`.
    pub fn indices(&self) -> Range<usize> {
        0..self.size
    }

    /// Asserts that the word count matches the size and that the unused bits are zero.
    #[cfg(test)]
    pub(crate) fn check_invariants(&self) {
        assert_eq!(word_count(self.size), self.words.len());
        let mut copy = self.clone();
        if self.size > 0 {
            copy.clear_unused();
        }
        assert!(copy == *self, "Non-zero unused portion, size={}", self.size);
    }
}

/// Most significant bit first.
impl fmt::Display for BitVector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.indices().rev().try_for_each(|i| f.write_str(if self.get(i) { "1" } else { "0" }))
    }
}
impl fmt::Debug for BitVector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BitVector({self})")
    }
}

/// Builds a [`BitVector`] by appending groups of bits, lowest index first.
///
/// `build` consumes the builder, so reuse does not compile.
#[derive(Default)]
pub struct Builder {
    size: usize,
    words: Vec<u64>,
}
impl Builder {
    /// A builder with no bits yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends the lowest `count` bits of `bits`.
    ///
    /// Bit 0 of `bits` gets the next free index. Higher bits of `bits` are ignored. Panics when `count` is
    /// above 64.
    #[track_caller]
    pub fn add(mut self, bits: u64, count: usize) -> Self {
        assert!(count <= 64, "Bad count arg ({count}).");
        if count == 0 {
            return self;
        }
        let bits = bits & low_bits(count);
        let offset = self.size % 64;
        if offset == 0 {
            self.words.push(bits);
        } else {
            *self.words.last_mut().expect("a partial word exists") |= bits << offset;
            if offset + count > 64 {
                self.words.push(bits >> (64 - offset));
            }
        }
        self.size += count;
        self
    }

    /// The vector of all bits added so far. Its size is the sum of the counts.
    pub fn build(self) -> BitVector {
        BitVector { size: self.size, words: self.words }
    }
}
