//! 256-entry byte tables on the vector layer.
//!
//! The layer's widest lookup is [`U8x::lookup16`], which zeroes lanes of 16
//! or more. XOR-ing a byte with `16 * k` leaves it below 16 exactly when its
//! high nibble is `k`, so ORing the sixteen lookups of the table's 16-byte
//! slices yields `table[value]` in every lane.
//!
//! That is sixteen shuffles per register: a win only where `lookup16` is a
//! native byte shuffle (AVX2, NEON). SSE2 has none, and the portable lanes
//! measured far slower than a scalar table loop.

use crate::vector::U8x;

/// A 256-entry byte table split into the sixteen slices [`U8x::lookup16`]
/// reads.
#[derive(Clone, Copy)]
pub struct ByteTable {
    slices: [[u8; 16]; 16],
}

impl ByteTable {
    pub fn new(table: &[u8; 256]) -> Self {
        Self {
            slices: std::array::from_fn(|k| std::array::from_fn(|index| table[16 * k + index])),
        }
    }

    /// `table[value]` in every lane.
    #[inline(always)]
    pub fn lookup<V: U8x>(&self, value: V) -> V {
        let mut out = value.lookup16(&self.slices[0]);
        let mut k = 1;
        while k < 16 {
            out = out.or(value.xor(V::splat(16 * k as u8)).lookup16(&self.slices[k]));
            k += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::for_each_backend;

    #[test]
    fn byte_table_matches_the_table_for_every_value_on_every_backend() {
        struct Every(ByteTable);
        impl crate::vector::U8Kernel for Every {
            type Output = Vec<u8>;
            fn run<V: U8x>(self) -> Vec<u8> {
                let values: Vec<u8> = (0..=255).collect();
                let mut out = vec![0; 256];
                for (src, dst) in values
                    .chunks_exact(V::LANES)
                    .zip(out.chunks_exact_mut(V::LANES))
                {
                    self.0.lookup(V::load(src)).store(dst);
                }
                out
            }
        }
        let table: [u8; 256] = std::array::from_fn(|v| (v as u8).wrapping_mul(167) ^ 0x5A);
        for (backend, out) in for_each_backend(|| Every(ByteTable::new(&table))) {
            assert_eq!(out, table, "{backend:?}");
        }
    }
}
