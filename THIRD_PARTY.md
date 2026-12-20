# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `rustc-hash`

By The Rust Project Developers, under the [MIT](licenses/rustc-hash/LICENSE-MIT) or
[Apache-2.0](licenses/rustc-hash/LICENSE-APACHE) license, as you choose. The hash is by Orson Peters.

| Files | Follow |
|:--|:--|
| `rustc_hash/specs/Lib.antt` | `add_to_hash`, `finish`, `multiply_mix` and `hash_bytes` in `src/lib.rs` of version 2.1.5, with its constants, written as a definition on numbers and lists |
| `rustc_hash/src/hasher.rt`, `rustc_hash/src/bytes.rt` | The same functions as code, with the crate's names and signatures |
| `rustc_hash/src/state.rt` | `FxBuildHasher` in its `src/lib.rs` and `FxSeededState` in its `src/seeded_state.rs`, and the aliases for maps and sets |
| `rustc_hash/proofs/Examples.antt` | Fourteen of the known hashes in its tests |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
