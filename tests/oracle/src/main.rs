// Copyright 2026 The rustc-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `rustc-hash` 2.1.5 gives.
//!
//! A line is `KIND START PATTERN SEED LENGTH` and then the four numbers of `cases.rs`, all in base 10. START is the
//! seed of the hasher. PATTERN, SEED and LENGTH name the bytes (`bytes.rs`). The kinds are:
//!
//! - `w`: one slice
//! - `p`: the same bytes in pieces
//! - `i`: in pieces, with one integer of each type after each
//! - `k`: keys of some types, as the standard library writes them
//! - `m`: what maps and sets give

mod api;
#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=1100).collect();
    lengths.extend([65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..200 {
        lengths.push((1100 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for pattern in 0..5 {
            for kind in [b'w', b'p', b'i', b'k', b'm'] {
                if kind == b'm' && (len > 1100 || len % 7 != 0) {
                    continue;
                }
                let start = match random.next() % 8 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => 1,
                    _ => random.next(),
                };
                let seed = random.next();
                write!(out, "{} {start} {pattern} {seed} {len}", kind as char).unwrap();
                for hash in cases::hashes(kind, start, pattern, seed, len) {
                    write!(out, " {hash}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
