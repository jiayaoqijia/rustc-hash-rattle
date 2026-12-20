// Copyright 2026 The rustc-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The rule of `FxLawfulHasher`, on top of the Rust crate's hasher.

use rustc_hash::FxHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

pub type LawfulMap<K, V> = HashMap<K, V, BuildHasherDefault<Lawful>>;
pub type LawfulSet<T> = HashSet<T, BuildHasherDefault<Lawful>>;

/// A slice of 1, 2, 4, 8 or 16 bytes is the number that it spells.
#[derive(Default)]
pub struct Lawful(FxHasher);

impl Hasher for Lawful {
    fn finish(&self) -> u64 {
        self.0.finish()
    }

    fn write(&mut self, bytes: &[u8]) {
        match bytes.len() {
            1 => self.0.write_u8(bytes[0]),
            2 => self.0.write_u16(u16::from_le_bytes(bytes.try_into().unwrap())),
            4 => self.0.write_u32(u32::from_le_bytes(bytes.try_into().unwrap())),
            8 => self.0.write_u64(u64::from_le_bytes(bytes.try_into().unwrap())),
            16 => self.0.write_u128(u128::from_le_bytes(bytes.try_into().unwrap())),
            _ => self.0.write(bytes),
        }
    }
}
