// Copyright 2026 The rustc-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times hashes and maps. This file also compiles against the Rust crate `rustc-hash`, with which it compares: see
// README.md.

use crate::FxLawfulMap;
use rustc_hash::{FxHashMap, FxHasher};
use std::collections::HashMap;
use std::hash::Hasher;
use std::hint::black_box;
use std::time::Instant;

fn numbers(count: usize) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(state ^ state >> 32);
    }
    out
}

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `$body` for each key in turn, whose results are added up
macro_rules! each {
    ($name:expr, $rounds:expr, $keys:expr, |$key:ident| $body:expr) => {{
        let rounds: usize = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let mut sum: u64 = 0;
            let start = Instant::now();
            for _ in 0..rounds {
                for $key in black_box($keys).iter() {
                    sum = sum.wrapping_add($body);
                }
            }
            best = best.min(start.elapsed().as_nanos() as u64);
            black_box(sum);
        }
        line($name, best, rounds as u64 * $keys.len() as u64);
    }};
}

fn integers(rounds: usize) {
    let keys = numbers(1024);
    each!("write_u32 and finish", rounds, &keys, |key| {
        let mut hasher = FxHasher::default();
        hasher.write_u32(*key as u32);
        hasher.finish()
    });
    each!("write_u64 and finish", rounds, &keys, |key| {
        let mut hasher = FxHasher::default();
        hasher.write_u64(*key);
        hasher.finish()
    });
    each!("write_u128 and finish", rounds, &keys, |key| {
        let mut hasher = FxHasher::default();
        hasher.write_u128((*key as u128) << 64 | *key as u128);
        hasher.finish()
    });
    let mut best = u64::MAX;
    for _ in 0..9 {
        let mut hasher = FxHasher::default();
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in black_box(&keys) {
                hasher.write_u64(key);
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
        black_box(hasher.finish());
    }
    line("write_u64, one after the other", best, rounds as u64 * 1024);
}

// Strings of the same length, at 64 places
fn strings(len: usize, rounds: usize) {
    let mut texts: Vec<Vec<u8>> = Vec::new();
    let numbers = numbers(64 * len);
    for i in 0..64 {
        let mut text: Vec<u8> = Vec::new();
        for j in 0..len {
            text.push(numbers[i * len + j] as u8);
        }
        texts.push(text);
    }
    let name = format!("write, {} bytes", len);
    each!(&name, rounds, &texts, |text| {
        let mut hasher = FxHasher::default();
        hasher.write(text);
        hasher.finish()
    });
}

// Strings of 1 to 32 bytes, in no order
fn mixed(rounds: usize) {
    let mut texts: Vec<Vec<u8>> = Vec::new();
    for number in numbers(1024) {
        let mut text: Vec<u8> = Vec::new();
        for i in 0..1 + (number >> 20) % 32 {
            text.push((number >> i) as u8);
        }
        texts.push(text);
    }
    each!("write, 1 to 32 bytes", rounds, &texts, |text| {
        let mut hasher = FxHasher::default();
        hasher.write(text);
        hasher.finish()
    });
}

// A map with integer keys, of this type
macro_rules! map {
    ($name:expr, $map:ident, $rounds:expr) => {{
        let rounds: usize = $rounds;
        let keys = numbers(10000);
        let mut fill = u64::MAX;
        let mut find = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                let mut map: $map<u64, u32> = $map::default();
                for &key in &keys {
                    map.insert(key, 1);
                }
                black_box(map.len());
            }
            fill = fill.min(start.elapsed().as_nanos() as u64);

            let mut map: $map<u64, u32> = $map::default();
            for &key in &keys {
                map.insert(key, 1);
            }
            let mut sum: u64 = 0;
            let start = Instant::now();
            for _ in 0..rounds {
                for key in &keys {
                    if let Some(count) = map.get(key) {
                        sum += *count as u64;
                    }
                }
            }
            find = find.min(start.elapsed().as_nanos() as u64);
            black_box(sum);
        }
        line(&format!("{}, 10,000 inserts, each", $name), fill, rounds as u64 * 10000);
        line(&format!("{}, get", $name), find, rounds as u64 * 10000);
    }};
}

pub fn all() {
    integers(2000);
    strings(3, 20000);
    strings(6, 20000);
    strings(15, 20000);
    strings(24, 20000);
    strings(64, 10000);
    strings(1024, 1000);
    strings(1 << 16, 20);
    mixed(2000);
    map!("FxHashMap", FxHashMap, 40);
    map!("FxLawfulMap", FxLawfulMap, 40);
    map!("HashMap, its default hasher", HashMap, 40);
}
