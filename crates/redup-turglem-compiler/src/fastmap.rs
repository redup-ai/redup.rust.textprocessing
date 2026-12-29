//! Hash map with a fast non-cryptographic hasher for internal tables.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Hash map using [`MixHasher`].
pub(crate) type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<MixHasher>>;

/// Hasher that mixes 32/64-bit keys and byte slices with a splitmix-style
/// avalanche function.
#[derive(Default)]
pub(crate) struct MixHasher {
    state: u64,
}

impl Hasher for MixHasher {
    fn finish(&self) -> u64 {
        self.state
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut state = self.state;
        for &byte in bytes {
            state ^= u64::from(byte);
            state = mix(state);
        }
        self.state = state;
    }

    fn write_u32(&mut self, value: u32) {
        self.state = mix(self.state ^ u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.state = mix(self.state ^ value);
    }
}

fn mix(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
