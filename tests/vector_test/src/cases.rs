// Copyright 2026 The rustc-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hashes of one line of the test file. tests/oracle compiles this file too, against the Rust crate, so both
// programs make the same calls. `api` has what differs: there, the hasher that the crate lacks is made of the crate's.

use crate::api::{Lawful, LawfulMap, LawfulSet};
use crate::bytes;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashMapSeed, FxHashSet, FxHashSetSeed, FxHasher, FxSeededState};
use std::hash::{BuildHasher, Hasher};

/// Writes an integer of each type, in an order that depends on the seed.
macro_rules! integers {
    ($hasher:expr, $seed:expr) => {
        for i in 0..12 {
            let seed: u64 = $seed;
            let x = seed.rotate_left(5 * i as u32);
            match (seed % 12 + 5 * i) % 12 {
                0 => $hasher.write_u8(x as u8),
                1 => $hasher.write_u16(x as u16),
                2 => $hasher.write_u32(x as u32),
                3 => $hasher.write_u64(x),
                4 => $hasher.write_usize(x as usize),
                5 => $hasher.write_u128((x as u128) << 64 | (x ^ 0x5a5a) as u128),
                6 => $hasher.write_i8(x as i8),
                7 => $hasher.write_i16(x as i16),
                8 => $hasher.write_i32(x as i32),
                9 => $hasher.write_i64(x as i64),
                10 => $hasher.write_isize(x as isize),
                _ => $hasher.write_i128((x as i128) << 64 | (x ^ 0xa5a5) as i128),
            }
        }
    };
}

/// The same through the trait, as a `Hash` does it
fn all<H: Hasher>(hasher: &mut H, data: &[u8], cuts: &[usize], seed: u64, with_integers: bool) -> u64 {
    let mut from = 0;
    for &to in cuts {
        hasher.write(&data[from..to]);
        if with_integers {
            integers!(hasher, seed ^ to as u64);
        }
        from = to;
    }
    hasher.finish()
}

pub fn hashes(kind: u8, start: u64, pattern: u64, seed: u64, len: usize) -> [u64; 4] {
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(start, &data),
        b'k' => keys(&data, seed),
        b'm' => maps(&data, start),
        _ => pieces(start, &data, &bytes::cuts(seed, len), seed, kind == b'i'),
    }
}

/// One slice
fn whole(start: u64, data: &[u8]) -> [u64; 4] {
    let mut seeded = FxHasher::with_seed(start as usize);
    seeded.write(data);
    let mut plain = FxHasher::default();
    plain.write(data);
    let mut lawful = Lawful::default();
    lawful.write(data);
    let mut built = FxSeededState::with_seed(start as usize).clone().build_hasher();
    [seeded.finish(), plain.finish(), lawful.finish(), all(&mut built, data, &[data.len()], 0, false)]
}

/// Slices one after the other, and integers between them
fn pieces(start: u64, data: &[u8], cuts: &[usize], seed: u64, with_integers: bool) -> [u64; 4] {
    let mut hasher = FxHasher::with_seed(start as usize);
    let mut from = 0;
    let mut on_the_way: u64 = 0;
    for &to in cuts {
        hasher.write(&data[from..to]);
        if with_integers {
            integers!(hasher, seed ^ to as u64);
        }
        on_the_way ^= hasher.clone().finish();
        from = to;
    }
    let by_trait = all(&mut FxBuildHasher.build_hasher(), data, cuts, seed, with_integers);
    let lawful = all(&mut Lawful::default(), data, cuts, seed, with_integers);
    [hasher.finish(), on_the_way, by_trait, lawful]
}

/// Keys of some types, as the standard library writes them
fn keys(data: &[u8], seed: u64) -> [u64; 4] {
    let mut text = String::new();
    for &byte in data {
        text.push((b'a' + byte % 26) as char);
    }
    let one = FxBuildHasher.hash_one(data) ^ FxBuildHasher.hash_one(seed as i32);
    let two = FxBuildHasher.hash_one(text.as_str());
    let state = FxSeededState::with_seed(seed as usize);
    let three = state.hash_one((seed as u8, seed ^ 99, data.len() % 2 == 0));
    let four = state.hash_one(text) ^ state.hash_one('x');
    [one, two, three, four]
}

macro_rules! fill {
    ($map:expr, $set:expr, $data:expr) => {{
        let (mut map, mut set) = ($map, $set);
        let mut sum: u64 = 0;
        for (i, &byte) in $data.iter().enumerate() {
            let key = byte as u64 * 0x0101_0000_0001 ^ i as u64 / 3;
            if let Some(old) = map.insert(key, i as u32) {
                sum += old as u64;
            }
            if i % 5 == 0 {
                set.insert(key);
            }
            if i % 7 == 0 {
                map.remove(&(key ^ 1));
            }
        }
        for i in 0..$data.len() as u64 * 2 {
            let key = i * 0x0101_0000_0001;
            sum += map.get(&key).copied().unwrap_or(3) as u64;
            if set.contains(&key) {
                sum += 1 << 40;
            }
        }
        sum ^ (map.len() as u64) << 48 ^ (set.len() as u64) << 56
    }};
}

/// What maps and sets give doesn't depend on the hash.
fn maps(data: &[u8], start: u64) -> [u64; 4] {
    let (map, set): (FxHashMap<u64, u32>, FxHashSet<u64>) = (FxHashMap::default(), FxHashSet::default());
    let one = fill!(map, set, data);
    let state = FxSeededState::with_seed(start as usize);
    let map: FxHashMapSeed<u64, u32> = FxHashMapSeed::with_hasher(state.clone());
    let set: FxHashSetSeed<u64> = FxHashSetSeed::with_hasher(state);
    let two = fill!(map, set, data);
    let (map, set): (LawfulMap<u64, u32>, LawfulSet<u64>) = (LawfulMap::default(), LawfulSet::default());
    let three = fill!(map, set, data);
    let mut words: FxHashMap<Vec<u8>, usize> = FxHashMap::default();
    for piece in data.chunks(3) {
        *words.entry(piece.to_vec()).or_insert(0) += 1;
    }
    let mut most: u64 = 0;
    for (_, &count) in &words {
        most = most.max(count as u64);
    }
    [one, two, three, most << 32 | words.len() as u64]
}
