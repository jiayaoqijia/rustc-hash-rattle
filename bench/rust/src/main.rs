// Copyright 2026 The rustc-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

// The Rust crate has no such map, and needs none: this is its own.
use rustc_hash::FxHashMap as FxLawfulMap;

fn main() {
    times::all();
}
