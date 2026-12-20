---
name: rustc-hash-rattle
description: "Use rustc-hash-rattle, Fx, the quick hash function of the Rust compiler (the crate rustc-hash 2.1.5) with proofs for Rattle. Use when Rattle code (.rt files) uses `FxHasher`, `FxHashMap`, `FxHashSet` or `FxBuildHasher`, when porting Rust code that uses the `rustc-hash` or `fxhash` crate, or when a proof has to say what such a hash is or what a map with it holds."
license: GPL-3.0-only
---

# rustc-hash-rattle

The hash of the Rust crate `rustc-hash` 2.1.5 for 64 bits. Its contracts are proved from a short definition, which is
the crate's own, so your proofs can build on them.

**Never use it for keys that strangers choose.** They can make all keys collide, whatever the seed. Use
[siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle) with a random key there.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rustc-hash-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rustc-hash-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rustc_hash_rattle")
   local_path_override(module_name = "rustc_hash_rattle", path = "../rustc-hash-rattle")
   ```

3. Add `"@rustc_hash_rattle//rustc_hash"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use rustc_hash::{FxBuildHasher, FxHashMap, FxHasher, FxLawfulMap};

let mut hasher = FxBuildHasher.build_hasher();    // or FxHasher::default(), FxHasher::with_seed(seed)
hasher.write_u32(7);
hasher.write(b"lamp");
let hash = hasher.finish();

let mut map: FxHashMap<u32, u32> = FxHashMap::default();          // as in Rust
let mut stock: FxLawfulMap<u32, u32> = FxLawfulMap::default();    // if a contract speaks of what is in it
```

- **There is no `FxHasher::new`**, here or in the crate.
- **Choose the map by what has to be proved.** A contract says nothing of a lookup in `FxHashMap`, and all that the
  standard library knows in `FxLawfulMap`. With integers as keys, both have the same hashes.
- **How a slice is cut matters**: `write(b"ab")` isn't `write(b"a")` and `write(b"b")`. Nor is `write_u32(n)` the same
  as `write` of its four bytes.
- **Don't store the hashes.** Other versions of the crate give other numbers.
- `FxRandomState` is missing.

## Prove with it

A contract sees a hasher as a number, the hash so far. `Rattle.rustc_hash.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `add word hash` | The hash after an integer of up to 64 bits |
| `add_wide number hash` | The hash after one of 128 bits |
| `write bytes hash` | The hash after a slice, which is `add (hash_bytes bytes) hash` |
| `modulo number (2 ^ 32)` | The unsigned number with the bits of a negative one, here for `i32` |
| `finish hash` | What `finish` gives |

| After | The fact is |
|:--|:--|
| `FxHasher::default()`, `FxBuildHasher.build_hasher()` | `result ≡ 0` |
| `FxHasher::with_seed(seed)` | `result ≡ seed` |
| `hasher.write_u32(number)` | `self.new ≡ add number self.old` |
| `hasher.write(bytes)` | `self.new ≡ write bytes.now self.old` |
| `hasher.finish()` | `result ≡ finish self.now` |

These hold for calls on an `FxHasher` itself. In code that is generic over `H: Hasher`, nothing is known of it.

`Rattle.rustc_hash.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `integers-differ seed m n small few same` | `m ≡ n`, if both are below `2 ^ 64` and have the same hash with this seed |
| `finish-same`, `add-word`, `add-hash` | The steps of that: each can be undone |
| `seeds-differ` | Two seeds never give the same hash for the same words |
| `add-small`, `words-small` | The hash so far is below `2 ^ 64` |
| `cuts-count`, `empty-counts`, `bytes-count`, `zeros`, `pairs-collide`, `slices-collide` | What the hash doesn't give |
| `fx_hasher` | `FxLawfulHasher` gives a key the same hash each time. The contracts of maps ask for it |

For a map, take `FxLawfulMap` and put this into `proofs/Lib.antt`, as
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does:

```antt
from Rattle.rustc_hash.specs.Lemmas use fx_hasher
from Rattle.std.specs.Lemmas.Lookups use with_maps

pub ruleset default_tactic = (with_maps, fx_hasher)
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
